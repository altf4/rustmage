pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::LAND)),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::VentureIntoDungeon(&[
            Card::from_catalogue_id(8693),
            Card::from_catalogue_id(8694),
            Card::from_catalogue_id(8695),
        ]),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::attached_mana(
            LAND_KIND,
            ManaProduction::colored(ChoiceColor::Green, 2),
        )],
    }],
    aura: Some(AuraSpec::LAND),

    ..CardRules::EMPTY
};
