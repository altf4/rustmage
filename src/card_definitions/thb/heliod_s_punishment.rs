const RESTRICTION: CombatRestriction = CombatRestriction {
    subject: Subject::Attached,
    attack: true,
    block: true,
    unless: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::CombatRestriction(RESTRICTION),
            StaticAbilityFragment::RemoveAttachedAbilities,
            StaticAbilityFragment::AttachmentActivation {
                ability: 0,
                tap_attachment: false,
            },
        ],
    }],
    activated: &[ActivatedAbility::tap(&[
        Instruction::RemoveGrantorCounterThenDestroyIfEmpty(CounterKind::Task),
    ])],
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Task, 4)],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
