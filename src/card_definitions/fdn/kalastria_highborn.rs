// Directly authored from complete pinned Oracle and XMage executable behavior.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Black],
                    ))],
                    2,
                ),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subtypes: &["Vampire"],
                ..DepartureRule::YOUR_OTHER_CREATURE_DIES
            }),
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::may_pay(
                    &[ResolutionCost::mana(ManaCost::with_symbols(
                        0,
                        &[ChoiceColor::Black],
                    ))],
                    2,
                ),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        },
    ],
    ..CardRules::EMPTY
};
