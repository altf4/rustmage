pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Create a Pest",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card::from_catalogue_id(8985), 1)],
            },
            SpellMode {
                text: "Draw and lose life",
                targets: TargetPlan::NONE,
                program: &[Instruction::draw(1), Instruction::lose_life(1)],
            },
            SpellMode {
                text: "Exile a graveyard",
                targets: one(TargetRule::Player {
                    opponent_only: false,
                }),
                program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
