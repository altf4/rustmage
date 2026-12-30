// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Elemental"])),
            &[Instruction::DamageByObject {
                actor: DamageActor::EventPower,
                players: Some(PlayerSet::Opponent),
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfLeaves,
            &[Instruction::ReturnLinkedExileToHand],
        ),
    ],

    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::BeholdAndExile,
            filter: SacrificeFilter {
                other: true,
                subtype: Some("Elemental"),
                ..SacrificeFilter::ANY
            },
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
