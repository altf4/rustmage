pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::DEFENDER,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[
                    SearchFilter::Creature,
                    SearchFilter::Keyword(Keywords::DEFENDER),
                ]),
                1,
            )),
        ],
    }],
    ..CardRules::EMPTY
};
