// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::LegendaryCreature),
        &[
            Instruction::may_if(OptionalCondition::SourceInZone(TargetZone::Battlefield), 1),
            Instruction::BecomeLegendaryEquipment {
                name: "Everflame, Heroes' Legacy",
                equip: 1,
                power: 3,
                toughness: 3,
            },
        ],
    )],
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::equip(generic(3)),
    ],
    extras: &CardExtras {
        self_granted_activation_templates: &[1],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
