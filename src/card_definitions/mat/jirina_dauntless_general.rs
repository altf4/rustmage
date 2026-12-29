const HUMANS: &[BattlefieldFilter] = &[BattlefieldFilter {
    subtype: Some("Human"),
    ..BattlefieldFilter::YOURS
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::ExileGraveyard(PlayerSet::Targeted)],
    }],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        &[Instruction::grant_group(
            BattlefieldGroup::Matching(HUMANS),
            Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
        )],
    )],
    ..CardRules::EMPTY
};
