// Direct typed behavior from the paired Oracle and pinned XMage sources.
const ABILITY: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
const CREATURES: StatValue = StatValue::Count(CountFilter::controlled(CREATURE_KIND));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 3,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            sorcery: true,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Loyalty,
                amount: AmountValue::Stat(CREATURES),
            }],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-1),
            sorcery: true,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                amount: AmountValue::Stat(CREATURES),
                power: 1,
                toughness: 1,
            }],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-8),
            sorcery: true,
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(12306))],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
