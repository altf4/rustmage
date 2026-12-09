const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
const ONE_POWER: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &TargetRule::Creature,
        predicate: &TargetPredicate::PowerAtLeast(1),
    },
    predicate: &TargetPredicate::PowerAtMost(1),
};
const ONE_ONE: TargetRule = TargetRule::Filtered {
    base: &TargetRule::Filtered {
        base: &ONE_POWER,
        predicate: &TargetPredicate::ToughnessAtLeast(1),
    },
    predicate: &TargetPredicate::ToughnessAtMost(1),
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        TAP,
        ActivatedAbility {
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality {
                    restriction: ManaRestriction::CreatureSpellSubtype("Phyrexian"),
                    retention: ManaRetention::Step,
                    spell_bonus: ManaSpellBonus::None,
                },
            })],
            ..TAP
        },
        ActivatedAbility {
            guard: ActivationGuard::StatAtLeast {
                value: StatValue::OpponentPoisonCounters,
                minimum: 3,
            },
            targets: one(ONE_ONE),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: 2,
                toughness: 1,
            }],
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
