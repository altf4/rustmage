// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[Instruction::Modal {
            modes: &[
                SpellMode::untargeted(
                    "Draw a card.",
                    &[Instruction::draw(1), Instruction::lose_life(2)],
                ),
                SpellMode::untargeted(
                    "Put a +1/+1 counter on Zuko.",
                    &[
                        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                        Instruction::lose_life(2),
                    ],
                ),
                SpellMode::untargeted(
                    "Add {R}.",
                    &[
                        Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 1)),
                        Instruction::lose_life(2),
                    ],
                ),
                SpellMode::untargeted(
                    "Exile Zuko, then return him to the battlefield under an opponent's control.",
                    &[
                        Instruction::ExileBattlefieldSourceReturnToOpponent,
                        Instruction::lose_life(2),
                    ],
                ),
            ],
            selection: ModeSelection::Once,
        }],
    )],
    ..CardRules::EMPTY
};
