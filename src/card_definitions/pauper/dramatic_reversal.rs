pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::UntapPermanentGroup(&[BattlefieldFilter {
            kinds: 0,
            relation: 0,
            nonland: true,
            tapped: None,
            without: Keywords::NONE,
            subtype: None,
            max_mana: u32::MAX,
        }])],
    ),
    ..CardRules::EMPTY
};
