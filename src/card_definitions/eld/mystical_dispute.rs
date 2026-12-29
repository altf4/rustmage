const BLUE: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::SpellCharacteristics {
        colors: colors::BLUE,
        min_mana: 0,
        max_mana: u64::MAX,
    },
    discount: generic(2),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::counter_unless_pay::<3>(
            CounterSubject::Targets,
        )],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(BLUE)],
    }],
    ..CardRules::EMPTY
};
