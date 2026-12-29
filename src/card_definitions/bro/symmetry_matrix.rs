pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::CreaturePowerEqualsToughness),
        &[
            Instruction::may_pay(&[ResolutionCost::mana(generic(1))], 1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
