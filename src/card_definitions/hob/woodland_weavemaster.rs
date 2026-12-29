// Direct Oracle implementation; pinned XMage has no class for this identity.
// Source-power mana and restriction analogues are pinned in paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Elf"])),
        &[Instruction::grow(Subject::Source, 1, 1)],
    )],
    activated: &[ActivatedAbility::tap(&[Instruction::AddMana(
        ManaProduction::Tagged {
            production: &ManaProduction::TapSourcePowerChoice { mask: colors::ALL },
            quality: &ManaQuality::restricted(ManaRestriction::SubtypeSpellOrActivation("Elf")),
        },
    )])],
    ..CardRules::EMPTY
};
