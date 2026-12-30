pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::your_permanent(ARTIFACT_KIND)),
            TargetSpec::one(TargetRule::opposing_permanent(
                ARTIFACT_KIND | CREATURE_KIND,
            )),
        ]),
        &[Instruction::ExchangeControlTargets],
    ),
    ..CardRules::EMPTY
};
