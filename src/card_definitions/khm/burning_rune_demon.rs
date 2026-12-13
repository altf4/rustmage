pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SearchDifferentNames(SearchSpec {
                filter: SearchFilter::NotNamed("Burning-Rune Demon"),
                maximum: 2,
                destination: SearchDestination::OpponentChosenHandRestGraveyard,
                tapped: false,
                reveal: true,
            }),
        ],
    }],
    ..CardRules::EMPTY
};
