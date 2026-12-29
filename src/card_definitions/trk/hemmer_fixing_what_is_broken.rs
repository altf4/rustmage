// Pinned XMage: Spacecraft hexproof applies only during Hemmer's controller's turn.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Spacecraft"),
                    ..CreatureFilter::YOURS
                },
                Keywords::HEXPROOF,
            )
            .during_your_turn(),
        )],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfBecomesTapped,
        targets: TargetPlan::NONE,
        program: &[Instruction::draw(1), Instruction::discard(1)],
    }],
    ..CardRules::EMPTY
};
