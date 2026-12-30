// Oracle and pinned XMage reviewed. The mode ceiling is captured at trigger time.
const DISCARD: Instruction = Instruction::discard(1);
const DRAW: Instruction = Instruction::draw(1);
const OFFICER: Instruction = Instruction::create_tokens(Card(6008), 1);
const GROW: Instruction = Instruction::grow_group(BattlefieldGroup::YOUR_CREATURES, 1, 0);
const MODES: &[SpellMode] = &[
    SpellMode::untargeted("Discard, then draw", &[DISCARD, DRAW]),
    SpellMode::untargeted("Create an Officer", &[OFFICER]),
    SpellMode::untargeted("Creatures get +1/+0", &[GROW]),
    SpellMode::untargeted(
        "Discard, draw, and create an Officer",
        &[DISCARD, DRAW, OFFICER],
    ),
    SpellMode::untargeted(
        "Discard, draw, and creatures get +1/+0",
        &[DISCARD, DRAW, GROW],
    ),
    SpellMode::untargeted(
        "Create an Officer and creatures get +1/+0",
        &[OFFICER, GROW],
    ),
    SpellMode::untargeted(
        "Discard, draw, create an Officer, and creatures get +1/+0",
        &[DISCARD, DRAW, OFFICER, GROW],
    ),
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfEntersOrAttacks,
        &[Instruction::Modal {
            modes: MODES,
            selection: ModeSelection::UpToStat {
                counts: &[1, 1, 1, 2, 2, 2, 3],
                maximum: StatValue::Sum(&[
                    StatValue::Fixed(1),
                    StatValue::Not(&StatValue::ControllerHandSize),
                    StatValue::Not(&StatValue::ControllerHandSize),
                ]),
            },
        }],
    )],
    ..CardRules::EMPTY
};
