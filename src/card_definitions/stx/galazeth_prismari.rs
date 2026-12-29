pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    }],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::Controlled(ARTIFACT_KIND),
            ManaProduction::Tagged {
                production: &ManaProduction::any_color(1),
                quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
            },
        )],
    }],
    ..CardRules::EMPTY
};
