// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE),
        program: &[Instruction::SetBaseStats {
            subject: Subject::Targets,
            power: Some(3),
            toughness: Some(3),
        }],
    }],
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLUE | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                3,
                &[ChoiceColor::Blue, ChoiceColor::Green],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Plant"]),
                    base: Some((5, 5)),
                    keywords: Keywords::TRAMPLE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: Some(colors::BLUE | colors::GREEN),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
