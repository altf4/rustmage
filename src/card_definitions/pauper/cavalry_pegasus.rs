pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::grant_group(
            BattlefieldGroup::Creatures(&[CreatureFilter {
                subtype: Some("Human"),
                attacking: true,
                ..CreatureFilter::ANY
            }]),
            Keywords::FLYING,
        )],
    }],
    ..CardRules::EMPTY
};
