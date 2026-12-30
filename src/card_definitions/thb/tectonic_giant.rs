const MODES: &[Instruction] = &[Instruction::modal(&[
    SpellMode::untargeted(
        "This creature deals 3 damage to each opponent.",
        &[Instruction::damage_players(PlayerSet::Opponent, 3)],
    ),
    SpellMode::untargeted(
        "Exile the top two cards of your library. Choose one of them. Until the end of your next turn, you may play that card.",
        &[Instruction::ExileTopChoosePlay {
            amount: AmountValue::Fixed(2),
            next_turn: true,
        }],
    ),
])];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[
        TriggeredAbility::attacks(MODES),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfTargeted {
                relation: CastRelation::Opponent,
                spells_only: true,
            },
            MODES,
        ),
    ],
    ..CardRules::EMPTY
};
