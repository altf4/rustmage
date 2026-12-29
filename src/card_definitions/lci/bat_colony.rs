const BAT: Card = Card::from_catalogue_id(5276);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: BAT,
            amount: AmountValue::CaveManaSpent,
            tapped: false,
        }]),
        TriggeredAbility {
            condition: TriggerCondition::enters_you(EntryPredicate::subtypes(&["Cave"])),
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
