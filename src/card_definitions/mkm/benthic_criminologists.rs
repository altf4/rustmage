pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[
            Instruction::may_sacrifice(SacrificeFilter::ARTIFACT, 1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
