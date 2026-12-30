pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DAMAGE_TO_OPPONENT,
        &[
            Instruction::may(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::Subtype("Forest"),
                1,
            )),
        ],
    )],
    ..CardRules::EMPTY
};
