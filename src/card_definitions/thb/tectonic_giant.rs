const MODES: &[Instruction] = &[Instruction::modal(&[
    SpellMode {
        text: "This creature deals 3 damage to each opponent.",
        targets: TargetPlan::NONE,
        program: &[Instruction::damage_players(PlayerSet::Opponent, 3)],
    },
    SpellMode {
        text: "Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.",
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileTopChoosePlay {
            amount: AmountValue::Fixed(2),
            next_turn: true,
        }],
    },
])];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: MODES,
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfTargeted {
                relation: CastRelation::Opponent,
                spells_only: true,
            },
            targets: TargetPlan::NONE,
            program: MODES,
        },
    ],
    ..CardRules::EMPTY
};
