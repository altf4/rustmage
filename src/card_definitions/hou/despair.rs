// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::affect_group(
            BattlefieldGroup::YOUR_CREATURES,
            BattlefieldGroupEffect::GrantTrigger {
                stats: Stats {
                    power: 0,
                    toughness: 0,
                },
                keywords: Keywords::MENACE,
                ability: 0,
            },
        )],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17477)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Granted(&TriggerCondition::SourceCombatDamageToPlayer),
        targets: TargetPlan::NONE,
        program: &[Instruction::Discard(
            PlayerSet::DamagedPlayer,
            AmountValue::Fixed(1),
        )],
    }],
    ..CardRules::EMPTY
};
