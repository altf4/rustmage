// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfEntersOrAttacks,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Stat(StatValue::ControlledCreaturePowerAtLeast {
                        minimum: 4,
                        other: false,
                    }),
                    result: LibraryExile::Remember,
                },
                Instruction::ScheduleStepWithExiledResult {
                    step: TriggerStep::End,
                    relation: CastRelation::You,
                    ability: 1,
                },
                Instruction::GrantExiled(ExileGrant::play(ExileWindow::UntilNextEndStep)),
            ],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::DamagePlayers(
                PlayerSet::Opponent,
                AmountValue::Multiple {
                    value: &AmountValue::DelayedExiledCardCount,
                    factor: 2,
                },
            )],
        ),
    ],
    ..CardRules::EMPTY
};
