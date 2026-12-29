pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::FLASH
        .union(Keywords::DEFENDER)
        .union(Keywords::HASTE),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue]))
        },
        one(TargetRule::YourUncastSpell),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    )],
    ..CardRules::EMPTY
};
