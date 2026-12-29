pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::mana(generic(1)),
                one(TargetRule::Filtered {
                    base: &TargetRule::YOUR_CREATURE,
                    predicate: &TargetPredicate::Subtype("Pirate"),
                }),
                &[Instruction::Equip(EquipMode::Standard)],
            )
        },
        ActivatedAbility::equip(generic(2)),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentTrigger(0),
        ],
    }],
    ..CardRules::EMPTY
};
