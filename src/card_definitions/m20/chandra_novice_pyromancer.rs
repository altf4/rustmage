const fn loyalty(
    amount: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(amount),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_PERMANENTS,
                predicates: &[TargetPredicate::Subtype("Elemental")],
                effect: BattlefieldGroupEffect::Modify {
                    power: 2,
                    toughness: 0,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::NONE,
                },
            }],
        ),
        loyalty(
            -1,
            TargetPlan::NONE,
            &[Instruction::AddMana(ManaProduction::Fixed([
                0, 0, 0, 2, 0, 0,
            ]))],
        ),
        loyalty(-2, one(TargetRule::Any), &[Instruction::damage(2)]),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
