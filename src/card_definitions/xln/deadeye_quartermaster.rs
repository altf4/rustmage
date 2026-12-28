pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AnyOf(&[
                    SearchFilter::Subtype("Equipment"),
                    SearchFilter::Subtype("Vehicle"),
                ]),
                1,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
