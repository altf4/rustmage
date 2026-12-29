pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::ZERO)
        },
        one(TargetRule::PowerAtMostX {
            base: &TargetRule::CREATURE,
            x: None,
        }),
        &[
            Instruction::ActivationX,
            Instruction::Tap(Subject::Targets),
            Instruction::PreventTargetControllerUntapWhileSourceTapped,
        ],
    )],
    ..CardRules::EMPTY
};
