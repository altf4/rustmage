// Pinned XMage: each upkeep chooses a mode that this exact permanent has not chosen.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Hail — Return up to one target creature an opponent controls with mana value 3 or less to its owner's hand.",
                    targets: TargetPlan::up_to(
                        1,
                        TargetRule::Object(ObjectTarget {
                            kinds: CREATURE_KIND,
                            max_mana: 3,
                            ..ObjectTarget::OPPONENTS
                        }),
                    ),
                    program: &[Instruction::RETURN_TO_HAND],
                },
                SpellMode::untargeted("Sensors — Draw two cards.", &[Instruction::draw(2)]),
                SpellMode::untargeted(
                    "Transport — Create two 1/1 red Officer creature tokens.",
                    &[Instruction::create_tokens(Card(6008), 2)],
                ),
                SpellMode::untargeted(
                    "Abandon Ship — You lose the game.",
                    &[Instruction::LoseGame(PlayerSet::Controller)],
                ),
            ],
            selection: ModeSelection::Once,
        }],
    )],
    ..CardRules::EMPTY
};
