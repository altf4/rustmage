const TREASURE: Card = Card::from_catalogue_id(5302);
const MODES: &[SpellMode] = &[
    SpellMode::untargeted(
        "Create a Treasure token.",
        &[Instruction::create_tokens(TREASURE, 1)],
    ),
    SpellMode {
        text: "Target creature can't block this turn.",
        targets: one(TargetRule::CREATURE),
        program: &[Instruction::prevent_blocking(Subject::Targets)],
    },
    SpellMode::untargeted(
        "Exile the top card of your library. You may play it this turn.",
        &[Instruction::exile_and_play_this_turn(1)],
    ),
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSubtypeAttacks {
            subtype: "Pirate",
            exclude: false,
        },
        &[Instruction::Modal {
            modes: MODES,
            selection: ModeSelection::OncePerTurn,
        }],
    )],
    ..CardRules::EMPTY
};
