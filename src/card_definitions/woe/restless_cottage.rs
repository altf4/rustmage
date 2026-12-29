// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::up_to(1, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[
            Instruction::create_tokens(Card::from_catalogue_id(5246), 1),
            Instruction::EXILE,
        ],
    }],
    activated: &[
        ActivatedAbility::tap_for_colors::<{ colors::BLACK | colors::GREEN }>(),
        ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(
                2,
                &[ChoiceColor::Black, ChoiceColor::Green],
            )),
            &[Instruction::AnimateSourceColored(
                AnimationSpec {
                    artifact: false,
                    creature_types: AnimationCreatureTypes::Additional(&["Horror"]),
                    base: Some((4, 4)),
                    keywords: Keywords::NONE,
                    duration: AnimationDuration::EndOfTurn,
                },
                20,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
