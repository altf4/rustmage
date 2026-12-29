pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::ScalingModifier(
                ScalingModifier::from_recipient(StatValue::SourceTotalCounters, 1, 1),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Type,
            fragments: &[StaticAbilityFragment::AttachedCharacteristics(
                &AttachedCharacteristics {
                    name: None,
                    form: PermanentForm::CreatureWithoutPlaneswalker,
                    creature_types: &[],
                    colors: &[],
                    base: None,
                },
            )],
        },
    ],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(generic(1)),
                one(TargetRule::your_permanent(PLANESWALKER_KIND)),
                &[Instruction::Equip(EquipMode::Planeswalker)],
            )
        },
        ActivatedAbility::equip(generic(3)),
    ],
    ..CardRules::EMPTY
};
