// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfAttacksDefendingPlayer,
        &[
            Instruction::LoseLife(PlayerSet::EventPlayer, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    )],
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::WHITE | colors::BLACK }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::White, ChoiceColor::Black],
            )),
            &[Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Nightmare"]),
                    base: Some((1, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                colors: Some(colors::WHITE | colors::BLACK),
                base_size: None,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
