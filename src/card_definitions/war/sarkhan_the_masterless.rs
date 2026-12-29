// Direct typed behavior from the pinned Oracle and XMage sources.

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureAttacksYouOrPlaneswalker,
        &[Instruction::ControlledSubtypeDealsDamageToEventObject {
            subtype: "Dragon",
            amount: 1,
        }],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::ReplaceControlledPermanentForms {
                kinds: PLANESWALKER_KIND,
                color: ChoiceColor::Red,
                spec: AnimationSpec {
                    creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
                    base: Some((4, 4)),
                    keywords: Keywords::FLYING,
                    ..AnimationSpec::UNTIL_END_OF_TURN
                },
            }],
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card::from_catalogue_id(5293), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
