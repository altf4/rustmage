pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfDies,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Exile and play two cards",
                targets: TargetPlan::NONE,
                program: &[Instruction::ExileTopPlay {
                    amount: 2,
                    next_turn: true,
                }],
            },
            SpellMode {
                text: "Create three Treasure tokens",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTokens {
                    token: Card::from_catalogue_id(5302),
                    amount: 3,
                    tapped: false,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
