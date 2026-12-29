pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_END_STEP,
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted("Draw a card.", &[Instruction::draw(1)]),
                SpellMode::untargeted(
                    "Each opponent loses 2 life and you gain 2 life.",
                    &[
                        Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
                        Instruction::gain_life(2),
                    ],
                ),
                SpellMode {
                    text: "This creature deals 3 damage to up to one other target creature or planeswalker.",
                    targets: TargetPlan::up_to(
                        1,
                        TargetRule::Object(ObjectTarget {
                            kinds: CREATURE_KIND | PLANESWALKER_KIND,
                            other: true,
                            ..ObjectTarget::ANY
                        }),
                    ),
                    program: &[Instruction::damage(3)],
                },
                SpellMode::untargeted(
                    "Exile this creature, then return it under an opponent's control.",
                    &[Instruction::ExileBattlefieldSourceReturnToOpponent],
                ),
            ],
            selection: ModeSelection::Once,
        }],
    )],
    ..CardRules::EMPTY
};
