pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::TapPermanentGroup(&[BattlefieldFilter {
            kinds: 16,
            relation: -1,
            nonland: false,
            tapped: None,
            without: Keywords::NONE,
            subtype: None,
            max_mana: u32::MAX,
        }])],
    ),
    ..CardRules::EMPTY
};
