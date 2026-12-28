pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec::CREATURE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersOrTargetedByAuraSpell {
            enchanted_creature: true,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5342), 1)],
    }],
    extras: &CardExtras {
        zone_replacement: Some(ZoneReplacementRule::ExileSelfInsteadOfGraveyard),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
