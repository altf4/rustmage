pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::TapPermanentGroup(&[BattlefieldFilter {
            kinds: 2,
            relation: 0,
            nonland: false,
            tapped: None,
            without: Keywords::NONE,
            subtype: None,
            max_mana: u32::MAX,
        }])],
    }],
    ..CardRules::EMPTY
};
