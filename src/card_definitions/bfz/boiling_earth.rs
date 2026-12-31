const SPELL_EFFECT: Instruction =
    Instruction::damage_group(BattlefieldGroup::OPPOSING_CREATURES, AmountValue::Fixed(1));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[SPELL_EFFECT]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(6, &[ChoiceColor::Red]),
            targets: TargetPlan::Single(AwakenSpec::LAND_TARGET),
            program: &[
                SPELL_EFFECT,
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
