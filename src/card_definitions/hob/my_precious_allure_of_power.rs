// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                life: 2,
                ..ActivationCost::mana(generic(2))
            },
            one(TargetRule::YOUR_CREATURE),
            &[Instruction::Equip(EquipMode::Standard)],
        )
    }],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::HEXPROOF),
            StaticAbilityFragment::AttachmentRule(Keywords::CANT_BE_BLOCKED),
        ],
    }],
    extras: &CardExtras {
        adventure_identity: Some("My Precious // Allure of Power"),
        adventure_spell: Some(Card(5409)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
