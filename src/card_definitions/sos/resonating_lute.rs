// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::tap_mana(
            ManaRecipients::Controlled(LAND_KIND),
            ManaProduction::Tagged {
                production: &ManaProduction::any_color(2),
                quality: &ManaQuality::restricted(ManaRestriction::InstantSorcery),
            },
        )],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::ControllerHandSize, 7),
        ..ActivatedAbility::tap(&[Instruction::draw(1)])
    }],
    ..CardRules::EMPTY
};
