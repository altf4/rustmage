pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    triggers: &[TriggeredAbility::dies(&[Instruction::draw(1)])],
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE.union(Keywords::MENACE)),
        ],
    }],
    extras: &CardExtras {
        plot_cost: Some(ManaCost::RED),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
