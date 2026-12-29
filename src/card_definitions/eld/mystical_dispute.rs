const BLUE: TargetSpellReduction = TargetSpellReduction {
    rule: TargetRule::SpellCharacteristics {
        colors: 2,
        min_mana: 0,
        max_mana: u64::MAX,
    },
    discount: generic(2),
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::SPELL),
        &[Instruction::CounterUnlessPay {
            subject: CounterSubject::Targets,
            cost: generic(3),
            exile: false,
            unpaid_skip: 0,
        }],
    ),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::TargetCostReduction(BLUE)],
    }],
    ..CardRules::EMPTY
};
