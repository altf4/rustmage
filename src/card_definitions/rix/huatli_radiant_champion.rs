// Direct typed behavior from the paired Oracle and pinned XMage sources.
const CREATURES: StatValue = StatValue::Count(CountFilter::controlled(CREATURE_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Loyalty,
                amount: AmountValue::Stat(CREATURES),
            }],
        ),
        ActivatedAbility::loyalty(
            -1,
            one(TargetRule::CREATURE),
            &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(CREATURES),
                power: 1,
                toughness: 1,
            }],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::CreateEmblem(Card::from_catalogue_id(12306))],
        ),
    ],
    ..CardRules::EMPTY
};
