const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(
    ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Black])),
    &[],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceDrawWithLinkedFaceDownExile],
    }],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 3, 0, 0, 0],
                ..ABILITY.cost
            },
            program: &[Instruction::draw(7)],
            ..ABILITY
        },
        ActivatedAbility {
            program: &[
                Instruction::ReturnLinkedExileToHandRememberCount,
                Instruction::LoseLife(PlayerSet::Controller, AmountValue::MovedCount),
            ],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
