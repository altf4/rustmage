// Pinned XMage: each upkeep chooses a mode that this exact permanent has not chosen.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal {
            modes: &[
                SpellMode {
                    text: "Hail — Return up to one target creature an opponent controls with mana value 3 or less to its owner's hand.",
                    targets: TargetPlan::up_to(
                        1,
                        TargetRule::Object(ObjectTarget {
                            kinds: 1,
                            max_mana: 3,
                            ..ObjectTarget::OPPONENTS
                        }),
                    ),
                    program: &[Instruction::RETURN_TO_HAND],
                },
                SpellMode {
                    text: "Sensors — Draw two cards.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::draw(2)],
                },
                SpellMode {
                    text: "Transport — Create two 1/1 red Officer creature tokens.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::create_tokens(Card(6008), 2)],
                },
                SpellMode {
                    text: "Abandon Ship — You lose the game.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::LoseGame(PlayerSet::Controller)],
                },
            ],
            selection: ModeSelection::Once,
        }],
    }],
    ..CardRules::EMPTY
};
