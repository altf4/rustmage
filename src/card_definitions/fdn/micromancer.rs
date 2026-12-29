pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(1),
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[
                    SearchFilter::Kinds(INSTANT_OR_SORCERY),
                    SearchFilter::ManaValue {
                        minimum: 1,
                        maximum: 1,
                    },
                ]),
                1,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
