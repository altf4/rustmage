// Direct typed behavior from complete Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::tap(&[Instruction::AddMana(ManaProduction::Tagged {
            production: &ManaProduction::any_color(1),
            quality: &ManaQuality::restricted(ManaRestriction::ChosenSubtypeSpellOrActivation),
        })]),
    ],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::CreatureTypes(&[
            "Elemental",
            "Elf",
            "Faerie",
            "Giant",
            "Goblin",
            "Kithkin",
            "Merfolk",
            "Treefolk",
        ])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
