const TARGET: TargetSpec = TargetSpec::one(TargetRule::Union(&[
    TargetRule::CREATURE,
    TargetRule::PLANESWALKER,
]));
const SPELL_EFFECT: Instruction = Instruction::DESTROY;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::Single(TARGET), &[SPELL_EFFECT]),
    extras: &CardExtras {
        awaken: Some(&AwakenSpec {
            mana: ManaCost::with_symbols(5, &[ChoiceColor::Black; 2]),
            targets: TargetPlan::Groups(&[TARGET, AwakenSpec::LAND_TARGET]),
            program: &[
                SPELL_EFFECT,
                Instruction::SelectGroup(1),
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 4),
                Instruction::animate(Subject::Targets, &AwakenSpec::LAND_FORM),
            ],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
