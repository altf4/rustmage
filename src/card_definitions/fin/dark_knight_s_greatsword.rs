pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card(5328),
    }])],
    activated: &[ActivatedAbility {
        sorcery: true,
        once_per_turn: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                life: 3,
                ..ActivationCost::ZERO
            },
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Knight"),
            StaticAbilityFragment::attachment_stats(3, 0),
        ],
    }],
    ..CardRules::EMPTY
};
