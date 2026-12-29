pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::MaySkipOwnUntap],
    }],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::ARTIFACT),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::PreventTargetControllerUntapWhileSourceTapped,
        ],
    )],
    ..CardRules::EMPTY
};
