const TAP: ActivationCost = ActivationCost {
    tap: true,
    ..ActivationCost::ZERO
};
const BASE: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: TAP,
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        BASE,
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                mana_component: true,
                ..TAP
            },
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Charge,
                amount: 1,
            }],
            ..BASE
        },
        ActivatedAbility {
            cost: ActivationCost {
                remove: Some((Some(CounterKind::Charge), 1)),
                ..TAP
            },
            program: &[Instruction::AddMana(ManaProduction::Tagged {
                production: &ManaProduction::any_color(2),
                quality: &ManaQuality {
                    restriction: ManaRestriction::KickedSpell,
                    spell_bonus: ManaSpellBonus::None,
                    retention: ManaRetention::Step,
                },
            })],
            ..BASE
        },
    ],
    ..CardRules::EMPTY
};
