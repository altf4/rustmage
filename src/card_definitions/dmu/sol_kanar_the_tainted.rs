pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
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
                    text: "Each opponent loses 2 life and you gain 2 life.",
                    targets: TargetPlan::NONE,
                    program: &[
                        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
                        Instruction::gain_life(2),
                    ],
                },
                SpellMode {
                    text: "This creature deals 3 damage to up to one other target creature or planeswalker.",
                    targets: TargetPlan::up_to(
                        1,
                        TargetRule::Object(ObjectTarget {
                            kinds: 1 | PLANESWALKER_KIND,
                            other: true,
                            ..ObjectTarget::ANY
                        }),
                    ),
                    program: &[Instruction::damage(3)],
                },
                SpellMode {
                    text: "Exile this creature, then return it under an opponent's control.",
                    targets: TargetPlan::NONE,
                    program: &[Instruction::ExileBattlefieldSourceReturnToOpponent],
                },
            ],
            selection: ModeSelection::Once,
        }],
    }],
    ..CardRules::EMPTY
};
