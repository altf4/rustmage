pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 7),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastByController,
        targets: TargetPlan::NONE,
        program: &[Instruction::SearchDifferentNames(
            SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[
                    SearchFilter::Subtype("Dragon"),
                    SearchFilter::NotNamed("Tiamat"),
                ]),
                5,
            ),
        )],
    }],

    ..CardRules::EMPTY
};
