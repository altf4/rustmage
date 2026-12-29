const TREASURE_MANA: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost {
        sacrifice: true,
        ..ActivationCost::TAP
    },
    &[Instruction::AddMana(ManaProduction::any_color(1))],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(7240),
        1,
    )])],
    activated: &[
        TREASURE_MANA,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [1, 1, 1, 1, 1, 0],
                mana_component: true,
                ..TREASURE_MANA.cost
            },
            program: &[Instruction::draw(3)],
            ..TREASURE_MANA
        },
    ],
    ..CardRules::EMPTY
};
