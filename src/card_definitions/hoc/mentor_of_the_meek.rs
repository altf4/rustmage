// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::CreaturePowerAtMost(2)),
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
