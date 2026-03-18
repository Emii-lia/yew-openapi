pub mod hooks;

use yew::{function_component, html, Html};
use crate::components::button::{Button, ButtonVariant};
use crate::components::card::{Card, CardAction, CardContent, CardDescription, CardFooter, CardHeader, CardTitle};
use crate::components::input::Input;
use crate::components::password_input::PasswordInput;
use crate::features::signup::hooks::use_signup;

#[function_component(Signup)]
pub fn signup() -> Html {
  let (
    form_data,
    error,
    handle_input_change,
    handle_submit
  ) = use_signup();

  html! {
    <div class={"Signup"}>
      <Card>
        <CardHeader>
          <CardTitle>{"Create your account"}</CardTitle>
          <CardDescription>
            {"Fill out the form below to create your account"}
          </CardDescription>
          <CardAction>
            <Button href={"/login"} variant={ButtonVariant::Secondary}>{"Login"}</Button>
          </CardAction>
        </CardHeader>
        <CardContent>
          <form>
            <div class="Signup__form">
              <div class="signup-input-group">
                <label class="signup-input-label" for="email">{"Fullname"}</label>
                <Input
                  id="name"
                  name="name"
                  r#type="text"
                  value={form_data.name.clone()}
                  onchange={handle_input_change.clone()}
                  errors={if let Some(errors) = error.get("name") { vec![errors.clone()] } else { vec![] }}
                  placeholder="John Doe"
                />
              </div>
              <div class="signup-input-group">
                <label class="signup-input-label" for="email">{"Email"}</label>
                <Input
                  id="email"
                  name="email"
                  r#type="email"
                  value={form_data.email.clone()}
                  onchange={handle_input_change.clone()}
                  errors={if let Some(errors) = error.get("email") { vec![errors.clone()] } else { vec![] }}
                  placeholder="m@example.com"
                />
              </div>
              <div class="signup-input-group">
                <label class="signup-input-label" for="password">{"Password"}</label>
                <PasswordInput
                  id="password"
                  name="password"
                  value={form_data.password.clone()}
                  onchange={handle_input_change.clone()}
                  errors={if let Some(errors) = error.get("password") { vec![errors.clone()] } else { vec![] }}
                />
              </div>
            </div>
          </form>
        </CardContent>
        <CardFooter>
          <Button class={"signup-submit"} onclick={handle_submit} disabled={!error.is_empty()}>
            {"Signup"}
          </Button>
        </CardFooter>
      </Card>
    </div>
  }
}