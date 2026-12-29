const PLAYERS: TargetPlan = TargetPlan::up_to(usize::MAX, TargetRule::PLAYER);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: PLAYERS,
            program: &[Instruction::discard_from(
                PlayerSet::Targeted,
                AmountValue::Fixed(1),
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::LegendaryCreature),
            targets: PLAYERS,
            program: &[
                Instruction::mill(PlayerSet::Targeted, 1),
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(1)),
            ],
        },
    ],
    ..CardRules::EMPTY
};
