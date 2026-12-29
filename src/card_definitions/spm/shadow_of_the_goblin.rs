// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_FIRST_MAIN,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::If {
                    guard: StepGuard::at_least(StatValue::ControllerHandSize, 1),
                    skip: 2,
                },
                Instruction::discard(1),
                Instruction::draw(1),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayFromOutsideOwnHand(
                &TriggerCondition::SpellCastOrLandPlayed,
            ),
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_players(PlayerSet::Opponent, 1)],
        },
    ],
    ..CardRules::EMPTY
};
