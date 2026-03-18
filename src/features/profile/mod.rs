pub mod hooks;

use yew::{function_component, html, Html};
use yew_icons::IconData;
use crate::components::Badge;
use crate::components::button::{Button, ButtonVariant};
use crate::components::card::{Card, CardContent, CardDescription, CardFooter, CardTitle};
use crate::features::profile::hooks::use_profile;
use crate::types::Color;

#[function_component(Profile)]
pub fn profile() -> Html {
  let (user, logout) = use_profile();

  html! {
    <div class="Profile">
      <Card>
        <CardContent>
          <CardTitle>{user.name.clone()}</CardTitle>
          <CardDescription>
            <Badge label={user.email.clone()} color={Color::Blue}/>
          </CardDescription>
        </CardContent>
        <CardFooter class="Profile__footer">
          <Button
            variant={ButtonVariant::Danger}
            icon={IconData::LUCIDE_LOG_OUT}
            onclick={logout}
          >
            {"Logout"}
          </Button>
        </CardFooter>
      </Card>
    </div>
  }
}