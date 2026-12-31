const TARGET: TargetSpec = TargetSpec::one(TargetRule::OPPONENT);
const SPELL_EFFECT: Instruction =
    Instruction::discard_from(PlayerSet::Targeted, AmountValue::Fixed(2));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::Single(TARGET), &[SPELL_EFFECT]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::Black]),
            targets: TargetPlan::Groups(&[TARGET, AwakenSpec::LAND_TARGET]),
            program: &[
                SPELL_EFFECT,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 3),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
