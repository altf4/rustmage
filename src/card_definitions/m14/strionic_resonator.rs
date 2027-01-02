pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(2)),
        one(TargetRule::Ability {
            controller: CastRelation::You,
            triggered_only: true,
        }),
        &[Instruction::COPY_TARGET_ABILITY],
    )],
    ..CardRules::EMPTY
};
