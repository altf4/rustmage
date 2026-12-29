pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted(
                    "Each player sacrifices a creature.",
                    &[Instruction::sacrifice(
                        PlayerSet::Each,
                        SacrificeFilter::CREATURE,
                        1,
                    )],
                ),
                SpellMode::untargeted(
                    "Draw a card and lose 1 life.",
                    &[Instruction::draw(1), Instruction::lose_life(1)],
                ),
                SpellMode::untargeted("Transform Henrika.", &[Instruction::TransformSource]),
            ],
            selection: ModeSelection::Once,
        }],
    )],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
