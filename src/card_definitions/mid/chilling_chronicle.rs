pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(1)),
        one(TargetRule::NONLAND_PERMANENT),
        &[
            Instruction::Tap(Subject::Targets),
            Instruction::TransformSource,
        ],
    )],
    ..CardRules::EMPTY
};
