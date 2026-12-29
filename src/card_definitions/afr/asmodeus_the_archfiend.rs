const ABILITY: ActivatedAbility =
    ActivatedAbility::untargeted(ActivationCost::mana(ManaCost::BLACK), &[]);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ReplaceDrawWithLinkedFaceDownExile],
    }],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                colored: [0, 0, 3, 0, 0, 0],
                ..ABILITY.cost
            },
            &[Instruction::draw(7)],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::BLACK),
            &[
                Instruction::ReturnLinkedExileToHandRememberCount,
                Instruction::LoseLife(PlayerSet::Controller, AmountValue::MovedCount),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
