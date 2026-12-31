const SPELL_EFFECT: Instruction = Instruction::grow_group(BattlefieldGroup::CREATURES, -2, -2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[SPELL_EFFECT]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::Black; 2]),
            targets: TargetPlan::Single(AwakenSpec::LAND_TARGET),
            program: &[
                SPELL_EFFECT,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
