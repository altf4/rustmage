pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersFromYourGraveyard,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 2 },
            Instruction::DiscardHand(PlayerSet::Controller),
            Instruction::Draw(PlayerSet::Controller, 3),
        ],
    }],
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 3,
        colored: [0, 0, 0, 2, 0, 0],
    })],
    keywords: Keywords::DOUBLE_STRIKE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::IntrinsicKeywords(
            Keywords::DOUBLE_STRIKE,
        )],
    }],
    ..CardRules::EMPTY
};
