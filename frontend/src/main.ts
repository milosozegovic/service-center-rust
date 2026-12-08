import { bootstrapApplication } from '@angular/platform-browser';
import { App } from './app/app';
import { appConfig } from './app/app.config';
import { readAppConfig } from './app/core/config/app-config';

bootstrapApplication(App, appConfig(readAppConfig())).catch((err) => console.error(err));
