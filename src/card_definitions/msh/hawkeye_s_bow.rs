// Complete Oracle body; the tapped event creature is the independent damage actor.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
            StaticAbilityFragment::attachment_stats(1, 0),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedCreatureBecomesTapped,
        &[Instruction::DamageByObject {
            actor: DamageActor::Event(AmountValue::Fixed(1)),
            players: Some(PlayerSet::Opponent),
        }],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
