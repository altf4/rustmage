// Battle cry affects the other creatures still attacking when it resolves.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::attacks(&[Instruction::grow_group(
            BattlefieldGroup::OTHER_ATTACKERS,
            1,
            0,
        )]),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrDies,
            &[Instruction::create_tokens(Card::from_catalogue_id(5276), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
