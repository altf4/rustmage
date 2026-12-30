// Complete Oracle/XMage: each printed target keeps its own controller role through resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
            TargetSpec::one(TargetRule::opposing_permanent(
                CREATURE_KIND | ARTIFACT_KIND,
            )),
        ]),
        &[Instruction::ExchangeControlTargets],
    ),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
