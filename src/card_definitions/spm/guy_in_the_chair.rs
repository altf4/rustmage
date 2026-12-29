const TAP: ActivationCost = ActivationCost::TAP;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[
        ActivatedAbility::untargeted(TAP, &[Instruction::AddMana(ManaProduction::any_color(1))]),
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost {
                    colored: [0, 0, 0, 0, 1, 0],
                    generic: 2,
                    mana_component: true,
                    ..TAP
                },
                one(TargetRule::Filtered {
                    base: &TargetRule::PERMANENT,
                    predicate: &TargetPredicate::Subtype("Spider"),
                }),
                &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            )
        },
    ],
    ..CardRules::EMPTY
};
