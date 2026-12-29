pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Exile and play two cards",
                targets: TargetPlan::NONE,
                program: &[Instruction::exile_and_play_through_next_turn(2)],
            },
            SpellMode {
                text: "Create three Treasure tokens",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 3)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
