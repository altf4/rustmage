pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::ChooseControlledPermanentToHand(
            SacrificeFilter::OTHER_CREATURE,
        )],
    }],
    ..CardRules::EMPTY
};
