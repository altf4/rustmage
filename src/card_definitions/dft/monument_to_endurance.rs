// Reverified complete typed behavior against pinned DFT Oracle and full XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted("Draw a card.", &[Instruction::draw(1)]),
                SpellMode::untargeted(
                    "Create a Treasure token.",
                    &[Instruction::create_tokens(Card(5302), 1)],
                ),
                SpellMode::untargeted(
                    "Each opponent loses 3 life.",
                    &[Instruction::LoseLife(
                        PlayerSet::Opponent,
                        AmountValue::Fixed(3),
                    )],
                ),
            ],
            selection: ModeSelection::OncePerTurn,
        }],
    )],
    ..CardRules::EMPTY
};
