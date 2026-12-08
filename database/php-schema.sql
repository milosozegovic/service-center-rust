CREATE TABLE public.users (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    email character varying(255),
    username character varying(255),
    email_verified_at timestamp(0) without time zone,
    password character varying(255) NOT NULL,
    remember_token character varying(100),
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone,
    deactivated_at timestamp(0) without time zone,
    language character varying(10),
    CONSTRAINT users_email_or_username CHECK (((email IS NOT NULL) OR (username IS NOT NULL)))
);
CREATE SEQUENCE public.users_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE public.users_id_seq OWNED BY public.users.id;
ALTER TABLE ONLY public.users ALTER COLUMN id SET DEFAULT nextval('public.users_id_seq'::regclass);
ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_email_unique UNIQUE (email);
ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_pkey PRIMARY KEY (id);
ALTER TABLE ONLY public.users
    ADD CONSTRAINT users_username_unique UNIQUE (username);
CREATE SCHEMA billing;
CREATE SCHEMA core;
CREATE SCHEMA crm;
CREATE SCHEMA inventory;
CREATE SCHEMA work;
CREATE TABLE core.custom_fields (
    id bigint NOT NULL,
    entity character varying(30) NOT NULL,
    asset_type_id bigint,
    key character varying(50) NOT NULL,
    label character varying(100) NOT NULL,
    type character varying(20) NOT NULL,
    options jsonb,
    required boolean DEFAULT false NOT NULL,
    searchable boolean DEFAULT false NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    archived_at timestamp(0) with time zone,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone
);
CREATE SEQUENCE core.custom_fields_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE core.custom_fields_id_seq OWNED BY core.custom_fields.id;
CREATE TABLE core.locations (
    id bigint NOT NULL,
    name character varying(100) NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone,
    address character varying(255),
    phone character varying(50),
    archived_at timestamp(0) with time zone
);
CREATE SEQUENCE core.locations_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE core.locations_id_seq OWNED BY core.locations.id;
CREATE TABLE core.model_has_permissions (
    permission_id bigint NOT NULL,
    model_type character varying(255) NOT NULL,
    model_id bigint NOT NULL
);
CREATE TABLE core.model_has_roles (
    role_id bigint NOT NULL,
    model_type character varying(255) NOT NULL,
    model_id bigint NOT NULL
);
CREATE TABLE core.permissions (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    guard_name character varying(255) NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);
CREATE SEQUENCE core.permissions_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE core.permissions_id_seq OWNED BY core.permissions.id;
CREATE TABLE core.role_has_permissions (
    permission_id bigint NOT NULL,
    role_id bigint NOT NULL
);
CREATE TABLE core.roles (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    guard_name character varying(255) NOT NULL,
    created_at timestamp(0) without time zone,
    updated_at timestamp(0) without time zone
);
CREATE SEQUENCE core.roles_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE core.roles_id_seq OWNED BY core.roles.id;
CREATE TABLE core.settings (
    key character varying(100) NOT NULL,
    value jsonb NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone
);
CREATE TABLE crm.asset_owner_changes (
    id bigint NOT NULL,
    asset_id bigint NOT NULL,
    from_client_id bigint NOT NULL,
    to_client_id bigint NOT NULL,
    user_id bigint,
    created_at timestamp(0) with time zone NOT NULL
);
CREATE SEQUENCE crm.asset_owner_changes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE crm.asset_owner_changes_id_seq OWNED BY crm.asset_owner_changes.id;
CREATE TABLE crm.asset_types (
    id bigint NOT NULL,
    name character varying(100) NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone,
    archived_at timestamp(0) with time zone
);
CREATE SEQUENCE crm.asset_types_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE crm.asset_types_id_seq OWNED BY crm.asset_types.id;
CREATE TABLE crm.assets (
    id bigint NOT NULL,
    client_id bigint NOT NULL,
    asset_type_id bigint NOT NULL,
    brand character varying(100),
    model character varying(100),
    identifier character varying(100),
    notes text,
    custom_fields jsonb DEFAULT '{}'::jsonb NOT NULL,
    search_text text NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone,
    deleted_at timestamp(0) with time zone
);
CREATE SEQUENCE crm.assets_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE crm.assets_id_seq OWNED BY crm.assets.id;
CREATE TABLE crm.clients (
    id bigint NOT NULL,
    type character varying(20) NOT NULL,
    name character varying(255) NOT NULL,
    phone character varying(50),
    email character varying(255),
    address character varying(255),
    postal_code character varying(20),
    city character varying(100),
    tax_number character varying(13),
    vat_number character varying(12),
    notes text,
    search_text text NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone,
    deleted_at timestamp(0) with time zone
);
CREATE SEQUENCE crm.clients_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE crm.clients_id_seq OWNED BY crm.clients.id;
CREATE TABLE inventory.categories (
    id bigint NOT NULL,
    name character varying(100) NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone
);
CREATE SEQUENCE inventory.categories_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE inventory.categories_id_seq OWNED BY inventory.categories.id;
CREATE TABLE inventory.items (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    unit_id bigint NOT NULL,
    category_id bigint,
    manufacturer character varying(100),
    part_number character varying(100) NOT NULL,
    part_number_key character varying(100),
    sku character varying(50),
    barcode character varying(50),
    compatible_models character varying(500),
    price_net numeric(12,2),
    price_gross numeric(12,2),
    price_includes_vat boolean,
    notes text,
    search_text text NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone,
    deleted_at timestamp(0) with time zone
);
CREATE SEQUENCE inventory.items_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE inventory.items_id_seq OWNED BY inventory.items.id;
CREATE TABLE inventory.receipts (
    id bigint NOT NULL,
    location_id bigint NOT NULL,
    supplier_id bigint,
    document_number character varying(50),
    notes text,
    user_id bigint,
    created_at timestamp(0) with time zone NOT NULL
);
CREATE SEQUENCE inventory.receipts_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE inventory.receipts_id_seq OWNED BY inventory.receipts.id;
CREATE TABLE inventory.stock_levels (
    item_id bigint NOT NULL,
    location_id bigint NOT NULL,
    quantity numeric(14,3) DEFAULT '0'::numeric NOT NULL,
    updated_at timestamp(0) with time zone
);
CREATE TABLE inventory.stock_movements (
    id bigint NOT NULL,
    item_id bigint NOT NULL,
    location_id bigint NOT NULL,
    type character varying(20) NOT NULL,
    quantity numeric(14,3) NOT NULL,
    balance_after numeric(14,3) NOT NULL,
    unit_cost numeric(12,2),
    receipt_id bigint,
    reason character varying(20),
    note text,
    user_id bigint,
    created_at timestamp(0) with time zone NOT NULL,
    order_id bigint
);
CREATE SEQUENCE inventory.stock_movements_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE inventory.stock_movements_id_seq OWNED BY inventory.stock_movements.id;
CREATE TABLE inventory.suppliers (
    id bigint NOT NULL,
    name character varying(255) NOT NULL,
    phone character varying(50),
    email character varying(255),
    notes text,
    archived_at timestamp(0) with time zone,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone
);
CREATE SEQUENCE inventory.suppliers_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE inventory.suppliers_id_seq OWNED BY inventory.suppliers.id;
CREATE TABLE inventory.units (
    id bigint NOT NULL,
    name character varying(20) NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone
);
CREATE SEQUENCE inventory.units_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE inventory.units_id_seq OWNED BY inventory.units.id;
CREATE TABLE work.order_accessories (
    id bigint NOT NULL,
    order_id bigint NOT NULL,
    description character varying(255) NOT NULL,
    serial_number character varying(100),
    "position" integer DEFAULT 0 NOT NULL
);
CREATE SEQUENCE work.order_accessories_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE work.order_accessories_id_seq OWNED BY work.order_accessories.id;
CREATE TABLE work.order_lines (
    id bigint NOT NULL,
    order_id bigint NOT NULL,
    kind character varying(10) NOT NULL,
    item_id bigint,
    description character varying(500),
    quantity numeric(14,3) NOT NULL,
    unit_price_net numeric(12,2) NOT NULL,
    unit_price_gross numeric(12,2) NOT NULL,
    price_includes_vat boolean NOT NULL,
    vat_rate numeric(5,2) NOT NULL,
    ordered_at timestamp(0) with time zone,
    expected_on date,
    arrived_at timestamp(0) with time zone,
    consumed_quantity numeric(14,3) DEFAULT '0'::numeric NOT NULL,
    consumed_location_id bigint,
    "position" integer DEFAULT 0 NOT NULL,
    created_by bigint,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone
);
CREATE SEQUENCE work.order_lines_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE work.order_lines_id_seq OWNED BY work.order_lines.id;
CREATE TABLE work.order_status_changes (
    id bigint NOT NULL,
    order_id bigint NOT NULL,
    from_status_id bigint,
    to_status_id bigint NOT NULL,
    user_id bigint,
    created_at timestamp(0) with time zone NOT NULL
);
CREATE SEQUENCE work.order_status_changes_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE work.order_status_changes_id_seq OWNED BY work.order_status_changes.id;
CREATE TABLE work.orders (
    id bigint NOT NULL,
    number character varying(30) NOT NULL,
    location_id bigint NOT NULL,
    client_id bigint NOT NULL,
    asset_id bigint NOT NULL,
    status_id bigint NOT NULL,
    status_changed_at timestamp(0) with time zone NOT NULL,
    assigned_to bigint,
    fault_description text NOT NULL,
    visible_damage text,
    notes text,
    under_warranty boolean DEFAULT false NOT NULL,
    client_approved_at timestamp(0) with time zone,
    client_approved_by bigint,
    search_text text NOT NULL,
    created_by bigint,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone,
    diagnostic_fee_net numeric(12,2),
    diagnostic_fee_gross numeric(12,2),
    diagnostic_fee_includes_vat boolean,
    diagnostic_fee_vat_rate numeric(5,2),
    diagnostic_fee_applies boolean
);
CREATE SEQUENCE work.orders_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE work.orders_id_seq OWNED BY work.orders.id;
CREATE TABLE work.statuses (
    id bigint NOT NULL,
    name character varying(100) NOT NULL,
    stage character varying(30) NOT NULL,
    color character varying(20) NOT NULL,
    "position" integer DEFAULT 0 NOT NULL,
    created_at timestamp(0) with time zone,
    updated_at timestamp(0) with time zone,
    archived_at timestamp(0) with time zone
);
CREATE SEQUENCE work.statuses_id_seq
    START WITH 1
    INCREMENT BY 1
    NO MINVALUE
    NO MAXVALUE
    CACHE 1;
ALTER SEQUENCE work.statuses_id_seq OWNED BY work.statuses.id;
ALTER TABLE ONLY core.custom_fields ALTER COLUMN id SET DEFAULT nextval('core.custom_fields_id_seq'::regclass);
ALTER TABLE ONLY core.locations ALTER COLUMN id SET DEFAULT nextval('core.locations_id_seq'::regclass);
ALTER TABLE ONLY core.permissions ALTER COLUMN id SET DEFAULT nextval('core.permissions_id_seq'::regclass);
ALTER TABLE ONLY core.roles ALTER COLUMN id SET DEFAULT nextval('core.roles_id_seq'::regclass);
ALTER TABLE ONLY crm.asset_owner_changes ALTER COLUMN id SET DEFAULT nextval('crm.asset_owner_changes_id_seq'::regclass);
ALTER TABLE ONLY crm.asset_types ALTER COLUMN id SET DEFAULT nextval('crm.asset_types_id_seq'::regclass);
ALTER TABLE ONLY crm.assets ALTER COLUMN id SET DEFAULT nextval('crm.assets_id_seq'::regclass);
ALTER TABLE ONLY crm.clients ALTER COLUMN id SET DEFAULT nextval('crm.clients_id_seq'::regclass);
ALTER TABLE ONLY inventory.categories ALTER COLUMN id SET DEFAULT nextval('inventory.categories_id_seq'::regclass);
ALTER TABLE ONLY inventory.items ALTER COLUMN id SET DEFAULT nextval('inventory.items_id_seq'::regclass);
ALTER TABLE ONLY inventory.receipts ALTER COLUMN id SET DEFAULT nextval('inventory.receipts_id_seq'::regclass);
ALTER TABLE ONLY inventory.stock_movements ALTER COLUMN id SET DEFAULT nextval('inventory.stock_movements_id_seq'::regclass);
ALTER TABLE ONLY inventory.suppliers ALTER COLUMN id SET DEFAULT nextval('inventory.suppliers_id_seq'::regclass);
ALTER TABLE ONLY inventory.units ALTER COLUMN id SET DEFAULT nextval('inventory.units_id_seq'::regclass);
ALTER TABLE ONLY work.order_accessories ALTER COLUMN id SET DEFAULT nextval('work.order_accessories_id_seq'::regclass);
ALTER TABLE ONLY work.order_lines ALTER COLUMN id SET DEFAULT nextval('work.order_lines_id_seq'::regclass);
ALTER TABLE ONLY work.order_status_changes ALTER COLUMN id SET DEFAULT nextval('work.order_status_changes_id_seq'::regclass);
ALTER TABLE ONLY work.orders ALTER COLUMN id SET DEFAULT nextval('work.orders_id_seq'::regclass);
ALTER TABLE ONLY work.statuses ALTER COLUMN id SET DEFAULT nextval('work.statuses_id_seq'::regclass);
ALTER TABLE ONLY core.custom_fields
    ADD CONSTRAINT core_custom_fields_entity_key_unique UNIQUE (entity, key);
ALTER TABLE ONLY core.permissions
    ADD CONSTRAINT core_permissions_name_guard_name_unique UNIQUE (name, guard_name);
ALTER TABLE ONLY core.roles
    ADD CONSTRAINT core_roles_name_guard_name_unique UNIQUE (name, guard_name);
ALTER TABLE ONLY core.custom_fields
    ADD CONSTRAINT custom_fields_pkey PRIMARY KEY (id);
ALTER TABLE ONLY core.locations
    ADD CONSTRAINT locations_pkey PRIMARY KEY (id);
ALTER TABLE ONLY core.model_has_permissions
    ADD CONSTRAINT model_has_permissions_pkey PRIMARY KEY (permission_id, model_id, model_type);
ALTER TABLE ONLY core.model_has_roles
    ADD CONSTRAINT model_has_roles_pkey PRIMARY KEY (role_id, model_id, model_type);
ALTER TABLE ONLY core.permissions
    ADD CONSTRAINT permissions_pkey PRIMARY KEY (id);
ALTER TABLE ONLY core.role_has_permissions
    ADD CONSTRAINT role_has_permissions_pkey PRIMARY KEY (permission_id, role_id);
ALTER TABLE ONLY core.roles
    ADD CONSTRAINT roles_pkey PRIMARY KEY (id);
ALTER TABLE ONLY core.settings
    ADD CONSTRAINT settings_pkey PRIMARY KEY (key);
ALTER TABLE ONLY crm.asset_owner_changes
    ADD CONSTRAINT asset_owner_changes_pkey PRIMARY KEY (id);
ALTER TABLE ONLY crm.asset_types
    ADD CONSTRAINT asset_types_pkey PRIMARY KEY (id);
ALTER TABLE ONLY crm.assets
    ADD CONSTRAINT assets_pkey PRIMARY KEY (id);
ALTER TABLE ONLY crm.clients
    ADD CONSTRAINT clients_pkey PRIMARY KEY (id);
ALTER TABLE ONLY inventory.categories
    ADD CONSTRAINT categories_pkey PRIMARY KEY (id);
ALTER TABLE ONLY inventory.items
    ADD CONSTRAINT items_pkey PRIMARY KEY (id);
ALTER TABLE ONLY inventory.receipts
    ADD CONSTRAINT receipts_pkey PRIMARY KEY (id);
ALTER TABLE ONLY inventory.stock_levels
    ADD CONSTRAINT stock_levels_pkey PRIMARY KEY (item_id, location_id);
ALTER TABLE ONLY inventory.stock_movements
    ADD CONSTRAINT stock_movements_pkey PRIMARY KEY (id);
ALTER TABLE ONLY inventory.suppliers
    ADD CONSTRAINT suppliers_pkey PRIMARY KEY (id);
ALTER TABLE ONLY inventory.units
    ADD CONSTRAINT units_pkey PRIMARY KEY (id);
ALTER TABLE ONLY work.order_accessories
    ADD CONSTRAINT order_accessories_pkey PRIMARY KEY (id);
ALTER TABLE ONLY work.order_lines
    ADD CONSTRAINT order_lines_pkey PRIMARY KEY (id);
ALTER TABLE ONLY work.order_status_changes
    ADD CONSTRAINT order_status_changes_pkey PRIMARY KEY (id);
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT orders_pkey PRIMARY KEY (id);
ALTER TABLE ONLY work.statuses
    ADD CONSTRAINT statuses_pkey PRIMARY KEY (id);
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT work_orders_number_unique UNIQUE (number);
CREATE INDEX model_has_permissions_model_id_model_type_index ON core.model_has_permissions USING btree (model_id, model_type);
CREATE INDEX model_has_roles_model_id_model_type_index ON core.model_has_roles USING btree (model_id, model_type);
CREATE INDEX crm_asset_owner_changes_asset_id_index ON crm.asset_owner_changes USING btree (asset_id);
CREATE INDEX crm_assets_client_id_index ON crm.assets USING btree (client_id);
CREATE INDEX inventory_items_category_id_index ON inventory.items USING btree (category_id);
CREATE INDEX inventory_items_part_number_key_index ON inventory.items USING btree (part_number_key);
CREATE UNIQUE INDEX inventory_items_sku_unique ON inventory.items USING btree (lower((sku)::text)) WHERE (deleted_at IS NULL);
CREATE INDEX inventory_receipts_supplier_id_index ON inventory.receipts USING btree (supplier_id);
CREATE INDEX inventory_stock_movements_item_id_id_index ON inventory.stock_movements USING btree (item_id, id);
CREATE INDEX inventory_stock_movements_order_id_index ON inventory.stock_movements USING btree (order_id);
CREATE INDEX inventory_stock_movements_receipt_id_index ON inventory.stock_movements USING btree (receipt_id);
CREATE INDEX work_order_accessories_order_id_index ON work.order_accessories USING btree (order_id);
CREATE INDEX work_order_lines_item_id_index ON work.order_lines USING btree (item_id);
CREATE INDEX work_order_lines_order_id_index ON work.order_lines USING btree (order_id);
CREATE INDEX work_order_status_changes_order_id_index ON work.order_status_changes USING btree (order_id);
CREATE INDEX work_orders_asset_id_index ON work.orders USING btree (asset_id);
CREATE INDEX work_orders_client_id_index ON work.orders USING btree (client_id);
CREATE INDEX work_orders_status_id_index ON work.orders USING btree (status_id);
ALTER TABLE ONLY core.custom_fields
    ADD CONSTRAINT core_custom_fields_asset_type_id_foreign FOREIGN KEY (asset_type_id) REFERENCES crm.asset_types(id);
ALTER TABLE ONLY core.model_has_permissions
    ADD CONSTRAINT core_model_has_permissions_permission_id_foreign FOREIGN KEY (permission_id) REFERENCES core.permissions(id) ON DELETE CASCADE;
ALTER TABLE ONLY core.model_has_roles
    ADD CONSTRAINT core_model_has_roles_role_id_foreign FOREIGN KEY (role_id) REFERENCES core.roles(id) ON DELETE CASCADE;
ALTER TABLE ONLY core.role_has_permissions
    ADD CONSTRAINT core_role_has_permissions_permission_id_foreign FOREIGN KEY (permission_id) REFERENCES core.permissions(id) ON DELETE CASCADE;
ALTER TABLE ONLY core.role_has_permissions
    ADD CONSTRAINT core_role_has_permissions_role_id_foreign FOREIGN KEY (role_id) REFERENCES core.roles(id) ON DELETE CASCADE;
ALTER TABLE ONLY crm.asset_owner_changes
    ADD CONSTRAINT crm_asset_owner_changes_asset_id_foreign FOREIGN KEY (asset_id) REFERENCES crm.assets(id);
ALTER TABLE ONLY crm.asset_owner_changes
    ADD CONSTRAINT crm_asset_owner_changes_from_client_id_foreign FOREIGN KEY (from_client_id) REFERENCES crm.clients(id);
ALTER TABLE ONLY crm.asset_owner_changes
    ADD CONSTRAINT crm_asset_owner_changes_to_client_id_foreign FOREIGN KEY (to_client_id) REFERENCES crm.clients(id);
ALTER TABLE ONLY crm.asset_owner_changes
    ADD CONSTRAINT crm_asset_owner_changes_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE SET NULL;
ALTER TABLE ONLY crm.assets
    ADD CONSTRAINT crm_assets_asset_type_id_foreign FOREIGN KEY (asset_type_id) REFERENCES crm.asset_types(id);
ALTER TABLE ONLY crm.assets
    ADD CONSTRAINT crm_assets_client_id_foreign FOREIGN KEY (client_id) REFERENCES crm.clients(id);
ALTER TABLE ONLY inventory.items
    ADD CONSTRAINT inventory_items_category_id_foreign FOREIGN KEY (category_id) REFERENCES inventory.categories(id);
ALTER TABLE ONLY inventory.items
    ADD CONSTRAINT inventory_items_unit_id_foreign FOREIGN KEY (unit_id) REFERENCES inventory.units(id);
ALTER TABLE ONLY inventory.receipts
    ADD CONSTRAINT inventory_receipts_location_id_foreign FOREIGN KEY (location_id) REFERENCES core.locations(id);
ALTER TABLE ONLY inventory.receipts
    ADD CONSTRAINT inventory_receipts_supplier_id_foreign FOREIGN KEY (supplier_id) REFERENCES inventory.suppliers(id);
ALTER TABLE ONLY inventory.receipts
    ADD CONSTRAINT inventory_receipts_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE SET NULL;
ALTER TABLE ONLY inventory.stock_levels
    ADD CONSTRAINT inventory_stock_levels_item_id_foreign FOREIGN KEY (item_id) REFERENCES inventory.items(id);
ALTER TABLE ONLY inventory.stock_levels
    ADD CONSTRAINT inventory_stock_levels_location_id_foreign FOREIGN KEY (location_id) REFERENCES core.locations(id);
ALTER TABLE ONLY inventory.stock_movements
    ADD CONSTRAINT inventory_stock_movements_item_id_foreign FOREIGN KEY (item_id) REFERENCES inventory.items(id);
ALTER TABLE ONLY inventory.stock_movements
    ADD CONSTRAINT inventory_stock_movements_location_id_foreign FOREIGN KEY (location_id) REFERENCES core.locations(id);
ALTER TABLE ONLY inventory.stock_movements
    ADD CONSTRAINT inventory_stock_movements_order_id_foreign FOREIGN KEY (order_id) REFERENCES work.orders(id);
ALTER TABLE ONLY inventory.stock_movements
    ADD CONSTRAINT inventory_stock_movements_receipt_id_foreign FOREIGN KEY (receipt_id) REFERENCES inventory.receipts(id);
ALTER TABLE ONLY inventory.stock_movements
    ADD CONSTRAINT inventory_stock_movements_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE SET NULL;
ALTER TABLE ONLY work.order_accessories
    ADD CONSTRAINT work_order_accessories_order_id_foreign FOREIGN KEY (order_id) REFERENCES work.orders(id) ON DELETE CASCADE;
ALTER TABLE ONLY work.order_lines
    ADD CONSTRAINT work_order_lines_consumed_location_id_foreign FOREIGN KEY (consumed_location_id) REFERENCES core.locations(id);
ALTER TABLE ONLY work.order_lines
    ADD CONSTRAINT work_order_lines_created_by_foreign FOREIGN KEY (created_by) REFERENCES public.users(id) ON DELETE SET NULL;
ALTER TABLE ONLY work.order_lines
    ADD CONSTRAINT work_order_lines_item_id_foreign FOREIGN KEY (item_id) REFERENCES inventory.items(id);
ALTER TABLE ONLY work.order_lines
    ADD CONSTRAINT work_order_lines_order_id_foreign FOREIGN KEY (order_id) REFERENCES work.orders(id) ON DELETE CASCADE;
ALTER TABLE ONLY work.order_status_changes
    ADD CONSTRAINT work_order_status_changes_from_status_id_foreign FOREIGN KEY (from_status_id) REFERENCES work.statuses(id);
ALTER TABLE ONLY work.order_status_changes
    ADD CONSTRAINT work_order_status_changes_order_id_foreign FOREIGN KEY (order_id) REFERENCES work.orders(id) ON DELETE CASCADE;
ALTER TABLE ONLY work.order_status_changes
    ADD CONSTRAINT work_order_status_changes_to_status_id_foreign FOREIGN KEY (to_status_id) REFERENCES work.statuses(id);
ALTER TABLE ONLY work.order_status_changes
    ADD CONSTRAINT work_order_status_changes_user_id_foreign FOREIGN KEY (user_id) REFERENCES public.users(id) ON DELETE SET NULL;
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT work_orders_asset_id_foreign FOREIGN KEY (asset_id) REFERENCES crm.assets(id);
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT work_orders_assigned_to_foreign FOREIGN KEY (assigned_to) REFERENCES public.users(id) ON DELETE SET NULL;
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT work_orders_client_approved_by_foreign FOREIGN KEY (client_approved_by) REFERENCES public.users(id) ON DELETE SET NULL;
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT work_orders_client_id_foreign FOREIGN KEY (client_id) REFERENCES crm.clients(id);
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT work_orders_created_by_foreign FOREIGN KEY (created_by) REFERENCES public.users(id) ON DELETE SET NULL;
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT work_orders_location_id_foreign FOREIGN KEY (location_id) REFERENCES core.locations(id);
ALTER TABLE ONLY work.orders
    ADD CONSTRAINT work_orders_status_id_foreign FOREIGN KEY (status_id) REFERENCES work.statuses(id);
