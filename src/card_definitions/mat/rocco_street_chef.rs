pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
            &[Instruction::ExileTopLibrary {
                players: PlayerSet::Each,
                amount: AmountValue::Fixed(1),
                result: LibraryExile::Grant(ExileGrant {
                    recipient: ExileRecipient::Owner,
                    ..ExileGrant::play(ExileWindow::UntilNextEndStep)
                }),
            }],
        ),
        TriggeredAbility {
            condition: TriggerCondition::CastFromExile(&TriggerCondition::SpellCastOrLandPlayedBy(
                CastRelation::Any,
            )),
            targets: one(TargetRule::CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::create_tokens(Card(5246), 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
