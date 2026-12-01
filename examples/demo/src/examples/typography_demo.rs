use gpui::{
    App, FontWeight, HighlightStyle, IntoElement, StyledText, UnderlineStyle, div, prelude::*, px,
};
use rsmarkup::prelude::*;
use rustcn::prelude::*;

pub fn typography_demo(cx: &App) -> impl IntoElement {
    let plan = "The king thought long and hard, and finally came up with a brilliant plan: he would tax the jokes in the kingdom.";
    let plan = StyledText::new(plan).with_highlights([(
        57..73,
        HighlightStyle {
            font_weight: Some(FontWeight::MEDIUM),
            color: Some(cx.theme().primary),
            underline: Some(UnderlineStyle {
                thickness: px(1.),
                color: None,
                wavy: false,
            }),
            ..Default::default()
        },
    )]);
    markup! {
        <div flex flex_col w_full>
            <Typography variant={TypographyVariant::H1}>
                "Taxing Laughter: The Joke Tax Chronicles"
            </Typography>
            <Typography variant={TypographyVariant::Lead} mt_6>
                "Once upon a time, in a far-off land, there was a very lazy king who spent all day lounging on his throne. One day, his advisors came to him with a problem: the kingdom was running out of money."
            </Typography>
            <Typography variant={TypographyVariant::H2} mt_10>
                "The King's Plan"
            </Typography>
            <Typography mt_6>{plan}</Typography>
            <Typography variant={TypographyVariant::Blockquote} mt_6>
                "\"After all,\" he said, \"everyone enjoys a good joke, so it's only fair that they should pay for the privilege.\""
            </Typography>
            <Typography variant={TypographyVariant::H3} mt_8>
                "The Joke Tax"
            </Typography>
            <Typography mt_6>
                "The king's subjects were not amused. They grumbled and complained, but the king was firm:"
            </Typography>
            <div flex flex_col mt_6 w_full text_size={cx.theme().text_base} line_height={px(24.)}>
                <div flex mt_2>
                    <div w_6 flex_none flex justify_end pr_2>"•"</div>
                    <div flex_1 min_w_0>"1st level of puns: 5 gold coins"</div>
                </div>
                <div flex mt_2>
                    <div w_6 flex_none flex justify_end pr_2>"•"</div>
                    <div flex_1 min_w_0>"2nd level of jokes: 10 gold coins"</div>
                </div>
                <div flex mt_2>
                    <div w_6 flex_none flex justify_end pr_2>"•"</div>
                    <div flex_1 min_w_0>"3rd level of one-liners : 20 gold coins"</div>
                </div>
            </div>
            <Typography mt_6>
                "As a result, people stopped telling jokes, and the kingdom fell into a gloom. But there was one person who refused to let the king's foolishness get him down: a court jester named Jokester."
            </Typography>
            <Typography variant={TypographyVariant::H3} mt_8>
                "Jokester's Revolt"
            </Typography>
            <Typography mt_6>
                "Jokester began sneaking into the castle in the middle of the night and leaving jokes all over the place: under the king's pillow, in his soup, even in the royal toilet. The king was furious, but he couldn't seem to stop Jokester."
            </Typography>
            <Typography mt_6>
                "And then, one day, the people of the kingdom discovered that the jokes left by Jokester were so funny that they couldn't help but laugh. And once they started laughing, they couldn't stop."
            </Typography>
            <Typography variant={TypographyVariant::H3} mt_8>
                "The People's Rebellion"
            </Typography>
            <Typography mt_6>
                "The people of the kingdom, feeling uplifted by the laughter, started to tell jokes and puns again, and soon the entire kingdom was in on the joke."
            </Typography>
            <div mt_6 w_full flex flex_col text_size={cx.theme().text_base} line_height={px(24.)}>
                <div flex w_full>
                    <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 font_weight={FontWeight::BOLD}>"King's Treasury"</div>
                    <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_r_1 font_weight={FontWeight::BOLD}>"People's happiness"</div>
                </div>
                <div flex w_full>
                    <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1>"Empty"</div>
                    <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_r_1>"Overflowing"</div>
                </div>
                <div flex w_full bg={cx.theme().muted}>
                    <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1>"Modest"</div>
                    <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_r_1>"Satisfied"</div>
                </div>
                <div flex w_full>
                    <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_b_1>"Full"</div>
                    <div flex_1 min_w_0 px_4 py_2 border_color={cx.theme().border} border_l_1 border_t_1 border_r_1 border_b_1>"Ecstatic"</div>
                </div>
            </div>
            <Typography mt_6>
                "The king, seeing how much happier his subjects were, realized the error of his ways and repealed the joke tax. Jokester was declared a hero, and the kingdom lived happily ever after."
            </Typography>
            <Typography mt_6>
                "The moral of the story is: never underestimate the power of a good laugh and always be careful of bad ideas."
            </Typography>
        </div>
    }
}
