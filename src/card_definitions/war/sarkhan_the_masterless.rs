// Direct typed behavior from the pinned Oracle and XMage sources.
const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }
}
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::CreatureAttacksYouOrPlaneswalker,
        targets: TargetPlan::NONE,
        program: &[Instruction::ControlledSubtypeDealsDamageToEventObject {
            subtype: "Dragon",
            amount: 1,
        }],
    }],
    activated: &[
        loyalty(
            1,
            TargetPlan::NONE,
            &[Instruction::ReplaceControlledPermanentForms {
                kinds: PLANESWALKER_KIND,
                color: ChoiceColor::Red,
                spec: AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
                    base: Some((4, 4)),
                    keywords: Keywords::FLYING,
                    duration: AnimationDuration::EndOfTurn,
                },
            }],
        ),
        loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5293),
                amount: 1,
                tapped: false,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
