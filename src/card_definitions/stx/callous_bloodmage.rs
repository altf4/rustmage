pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Create a Pest",
                targets: TargetPlan::NONE,
                program: &[Instruction::CreateTokens {
                    token: Card::from_catalogue_id(8985),
                    amount: 1,
                    tapped: false,
                }],
            },
            SpellMode {
                text: "Draw and lose life",
                targets: TargetPlan::NONE,
                program: &[
                    Instruction::Draw(PlayerSet::Controller, 1),
                    Instruction::LoseLife(PlayerSet::Controller, 1),
                ],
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
