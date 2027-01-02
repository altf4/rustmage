const DRAGON: AnimationSpec = AnimationSpec {
    creature_types: AnimationCreatureTypes::Named(&["Dragon"]),
    base: Some((4, 4)),
    keywords: Keywords::FLYING,
    ..AnimationSpec::UNTIL_END_OF_TURN
};
const BLUE_RED: Option<u8> = Some(colors::BLUE | colors::RED);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::RemoveAbilities {
                subject: Subject::Targets,
                duration: AnimationDuration::EndOfTurn,
            },
            Instruction::ChangeForm {
                subject: Subject::Targets,
                mode: AnimationTypeMode::PreserveCardTypes,
                spec: &DRAGON,
                colors: BLUE_RED,
                base_size: None,
            },
        ],
    ),
    extras: &CardExtras {
        overload: Some(&OverloadSpec {
            mana: ManaCost::with_symbols(
                3,
                &[
                    ChoiceColor::Blue,
                    ChoiceColor::Blue,
                    ChoiceColor::Red,
                    ChoiceColor::Red,
                ],
            ),
            program: &[Instruction::ChangePlayerCreatureForm {
                players: PlayerSet::Controller,
                spec: &DRAGON,
                colors: BLUE_RED,
                remove_abilities: true,
            }],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
