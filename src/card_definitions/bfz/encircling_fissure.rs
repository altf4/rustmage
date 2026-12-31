const PREVENT: Instruction =
    Instruction::PreventCombatDamageFromCreaturesControlledByThisTurn(PlayerSet::Targeted);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::OPPONENT), &[PREVENT]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(4, &[ChoiceColor::White]),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::OPPONENT),
                AwakenSpec::LAND_TARGET,
            ]),
            program: &[
                PREVENT,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
