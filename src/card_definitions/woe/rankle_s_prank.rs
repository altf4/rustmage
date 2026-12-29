// Direct typed behavior from the paired Oracle and pinned XMage sources.
const DISCARD: Instruction = Instruction::discard_from(PlayerSet::Each, AmountValue::Fixed(2));
const LOSE_LIFE: Instruction = Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(4));
const SACRIFICE: Instruction =
    Instruction::sacrifice(PlayerSet::Each, SacrificeFilter::CREATURE, 2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode::untargeted("Each player discards two cards.", &[DISCARD]),
        SpellMode::untargeted("Each player loses 4 life.", &[LOSE_LIFE]),
        SpellMode::untargeted(
            "Each player discards two cards and loses 4 life.",
            &[DISCARD, LOSE_LIFE],
        ),
        SpellMode::untargeted(
            "Each player sacrifices two creatures of their choice.",
            &[SACRIFICE],
        ),
        SpellMode::untargeted(
            "Each player discards two cards and sacrifices two creatures of their choice.",
            &[DISCARD, SACRIFICE],
        ),
        SpellMode::untargeted(
            "Each player loses 4 life and sacrifices two creatures of their choice.",
            &[LOSE_LIFE, SACRIFICE],
        ),
        SpellMode::untargeted(
            "Each player discards two cards, loses 4 life, and sacrifices two creatures of their choice.",
            &[DISCARD, LOSE_LIFE, SACRIFICE],
        ),
    ]),
    mode_counts: Some(&[1, 1, 2, 1, 2, 2, 3]),
    ..CardRules::EMPTY
};
