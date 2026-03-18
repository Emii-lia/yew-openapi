use yew::{function_component, html, Html};
use crate::components::button::{Button, ButtonVariant};

#[function_component]
pub(crate) fn Home() -> Html {
  html! {
    <div class="Home">
      <div class="yewi-container">
        <header class="yewi-header">
          <h1 class="yewi-title">{"Yewi"}</h1>
          <p class="yewi-tagline">{"Component-driven UI kit for Yew"}</p>
        </header>

        <main class="yewi-main">
          <p class="yewi-description">
            {"A modern UI library with Tailwind + SCSS styling, inspired by React/Next.js patterns."}
          </p>
          <div class="yewi-grid">
            <Button variant={ButtonVariant::Primary} href={"/signup"}>
              {"Get Started"}
            </Button>     
            <Button variant={ButtonVariant::Secondary} href={"/login"}>
              {"Login"}
            </Button>
          </div>
        </main>
      </div>
    </div>
  }
}