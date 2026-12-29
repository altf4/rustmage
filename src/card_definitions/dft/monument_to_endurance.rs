// Reverified complete typed behavior against pinned DFT Oracle and full XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Draw a card.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::draw(1)],
                },
                SpellMode {
                    text: "Create a Treasure token.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::create_tokens(Card(5302), 1)],
                },
                SpellMode {
                    text: "Each opponent loses 3 life.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::LoseLife(
                        PlayerSet::Opponent,
                        AmountValue::Fixed(3),
                    )],
                },
            ],
            selection: ModeSelection::OncePerTurn,
        }],
    }],
    ..CardRules::EMPTY
};
