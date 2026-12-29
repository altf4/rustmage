// Oracle and pinned XMage evidence are recorded in the paired provenance.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastFromYourGraveyard,
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING.union(Keywords::HASTE)),
        ],
    }],
    extras: &CardExtras {
        mayhem_cost: Some(generic(2)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
