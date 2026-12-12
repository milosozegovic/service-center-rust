use laravel::model::{Changes, Draft, Faker, Hooks, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::enums::crm::ClientType;
use crate::models::SoftDeletes;
use crate::support::{fake, search_text};

#[model(table = "crm.clients", hooks)]
pub struct Client {
    pub id: u64,
    pub r#type: ClientType,
    pub name: String,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub postal_code: Option<String>,
    pub city: Option<String>,
    pub tax_number: Option<String>,
    pub vat_number: Option<String>,
    pub notes: Option<String>,
    /// Name, phone, email, city and numbers, normalized for search.
    #[serde(skip)]
    pub search_text: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
    pub deleted_at: Option<Timestamp>,
}

impl SoftDeletes for Client {
    fn deleted_at(&self) -> Option<&Timestamp> {
        self.deleted_at.as_ref()
    }
}

/// A person has no tax numbers, and the search text follows the columns it's made of.
impl Hooks for Client {
    async fn creating(client: &mut Draft<Self>) -> laravel::Result<()> {
        if client.get(Client::r#type) == Some(&ClientType::Person) {
            client.set(Client::tax_number, None);
            client.set(Client::vat_number, None);
        }

        let text = |column| client.get(column).and_then(Option::as_deref);
        let search_text = search_text::normalize([
            client.get(Client::name).map(String::as_str),
            text(Client::phone),
            text(Client::email),
            text(Client::city),
            text(Client::tax_number),
            text(Client::vat_number),
        ]);
        client.set(Client::search_text, search_text);

        Ok(())
    }

    async fn updating(&mut self, _changes: &Changes<Self>) -> laravel::Result<()> {
        if self.r#type == ClientType::Person {
            self.tax_number = None;
            self.vat_number = None;
        }

        self.search_text = search_text::normalize([
            Some(self.name.as_str()),
            self.phone.as_deref(),
            self.email.as_deref(),
            self.city.as_deref(),
            self.tax_number.as_deref(),
            self.vat_number.as_deref(),
        ]);

        Ok(())
    }
}

#[factory(Client)]
pub struct ClientFactory;

const CITIES: [(&str, &str); 8] = [
    ("78000", "Banja Luka"),
    ("71000", "Sarajevo"),
    ("75000", "Tuzla"),
    ("76300", "Bijeljina"),
    ("74000", "Doboj"),
    ("88000", "Mostar"),
    ("72000", "Zenica"),
    ("79101", "Prijedor"),
];

impl ClientFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Client> {
        let (postal_code, city) = *fake.pick(&CITIES);

        create!(Client {
            r#type: ClientType::Person,
            name: format!("{} {}", fake.pick(&fake::FIRST_NAMES), fake.pick(&fake::LAST_NAMES)),
            phone: fake.boolean(90).then(|| fake::bothify(fake, "06#/###-###")),
            email: fake.boolean(40).then(|| fake.email()),
            address: fake.boolean(50).then(|| fake::street_address(fake)),
            postal_code,
            city,
            ..
        })
    }

    pub fn company(self) -> Self {
        self.state(|client, fake| {
            let name = format!(
                "{} {} d.o.o.",
                fake.pick(&["Elektro", "Gradnja", "Drvo", "Metal", "Agro", "Auto"]),
                fake.pick(&fake::LAST_NAMES),
            );

            client
                .r#type(ClientType::Company)
                .name(name)
                .address(fake::street_address(fake))
                .email(fake.email())
                .tax_number(format!("4{}", fake::bothify(fake, "############")))
                .vat_number(fake::bothify(fake, "############"))
        })
    }
}
