// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::INDESTRUCTIBLE).when(StatValue::Not(&StatValue::Count(
                CountFilter::battlefield(CastRelation::Opponent, CREATURE_KIND),
            ))),
        )],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::CreatureCardLeavesOpponentGraveyard,
        },
        &[
            Instruction::may_discard(1, 2),
            Instruction::If {
                guard: StepGuard::SourceInYourGraveyard,
                skip: 1,
            },
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    )],
    ..CardRules::EMPTY
};
