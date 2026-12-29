// Complete Oracle text; pinned XMage inventory records absence of a card class.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::SourceChosenManaValueParity,
            ordinal: None,
        },
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted(
                    "Put a +1/+1 counter on Gollum.",
                    &[Instruction::put_counters(
                        Subject::Source,
                        CounterKind::PlusOne,
                        1,
                    )],
                ),
                SpellMode::untargeted(
                    "Each opponent loses 2 life and you gain 2 life.",
                    &[
                        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
                        Instruction::gain_life(2),
                    ],
                ),
                SpellMode::untargeted("Draw a card.", &[Instruction::draw(1)]),
            ],
            selection: ModeSelection::Once,
        }],
    )],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::ManaValueParity),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
