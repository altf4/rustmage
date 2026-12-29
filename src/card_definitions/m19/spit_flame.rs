// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::damage(4)]),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Dragon"])),
        },
        &[
            Instruction::MayPayMana {
                cost: ManaCost::with_symbols(0, &[ChoiceColor::Red]),
                skip: 1,
            },
            Instruction::ReturnSourceToHand(TargetZone::Graveyard),
        ],
    )],
    ..CardRules::EMPTY
};
