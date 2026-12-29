pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::your_permanent(0)),
            TargetSpec::one(TargetRule::opposing_permanent(0)),
        ]),
        program: &[Instruction::SacrificeTargetsThenRevealTopPermanent],
    }],
    ..CardRules::EMPTY
};
