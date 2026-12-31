pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::NamedModes(&["Khans", "Dragons"])),
        entry_mode_triggers: &[(0, 0), (1, 1)],
        ..CardExtras::EMPTY
    },
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_UPKEEP,
            &[Instruction::exile_and_play_this_turn(1)],
        ),
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                relation: CastRelation::You,
                kinds: CREATURE_KIND,
                ..DepartureRule::ANY
            }),
            targets: one(TargetRule::Any),
            program: &[Instruction::damage(1)],
        },
    ],
    ..CardRules::EMPTY
};
