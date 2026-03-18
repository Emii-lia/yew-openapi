pub mod hooks;

use yew::{function_component, html, Html};
use crate::components::button::{Button, ButtonVariant};
use crate::components::card::{Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
use crate::components::input::Input;
use crate::components::password_input::PasswordInput;
use crate::features::login::hooks::use_login;

#[function_component(Login)]
pub fn login() -> Html {
  let (form_data, handle_input_change, handle_submit) = use_login();
  html! {
    <div class={"Login"}>
      <Card>
        <CardHeader>
          <CardTitle>{"Login to your account"}</CardTitle>
          <CardDescription>
            {"Enter your email below to login to your account"}
          </CardDescription>
          <CardAction>
            <Button href={"/signup"} variant={ButtonVariant::Secondary}>{"Sign Up"}</Button>
          </CardAction>
        </CardHeader>
        <CardContent>
          <form>
            <div class="Login__form">
              <div class="login-input-group">
                <label class="login-input-label" for="email">{"Email"}</label>
                <Input
                  id="email"
                  name="email"
                  r#type="email"
                  value={form_data.email.clone()}
                  onchange={handle_input_change.clone()}
                  placeholder="m@example.com"
                />
              </div>
              <div class="login-input-group">
                <div class="forgot-password">
                  <label class="login-input-label" for="password">{"Password"}</label>
                  <a
                    href="/"
                    class={"forgot-password__link"}
                  >
                    {"Forgot your password?"}
                  </a>
                </div>
                <PasswordInput
                  id="password"
                  name="password"
                  value={form_data.password.clone()}
                  onchange={handle_input_change.clone()}
                />
              </div>
            </div>
          </form>
        </CardContent>
        <CardFooter>
          <Button class={"login-submit"} onclick={handle_submit.clone()}>
            {"Login"}
          </Button>
        </CardFooter>
      </Card>
    </div>
  }
}