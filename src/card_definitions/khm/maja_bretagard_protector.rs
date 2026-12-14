const ANTHEM: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Creatures {
        relation: 0,
        other: true,
        enchanted_by_controller: false,
    },
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 1,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, ANTHEM)],
    }],
    extras: &CardExtras {
        live_static_effects: &[ANTHEM],
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LandEntersYou,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card::from_catalogue_id(9295),
            amount: 1,
            tapped: false,
        }],
    }],
    ..CardRules::EMPTY
};
