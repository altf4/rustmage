const ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const BASIC_SWAMPS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 2,
    exclude: 0,
    subtype: Some("Swamp"),
    basic: true,
    other: false,
    cards_only: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 0, 0, 1,
            ]))],
            ..ABILITY
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                tap: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::AddMana(ManaProduction::ChoiceStat {
                colors: 1 << 2,
                amount: &BASIC_SWAMPS,
            })],
            ..ABILITY
        },
    ],
    ..CardRules::EMPTY
};
