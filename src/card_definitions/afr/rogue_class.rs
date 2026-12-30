const MENACE: KeywordGrant = KeywordGrant::matching(CreatureFilter::YOURS, Keywords::MENACE)
    .when(StatValue::SourceClassLevelAtLeast(2));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURE_COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::ExileLibraryTopLinkedFaceDownLook {
            player: PlayerSet::DamagedPlayer,
            amount: 1,
        }],
    )],
    activated: &[
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(1),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    1,
                    &[ChoiceColor::Blue, ChoiceColor::Black],
                )),
                &[Instruction::GainClassLevel(2)],
            )
        },
        ActivatedAbility {
            guard: ActivationGuard::ClassLevelExactly(2),
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::mana(ManaCost::with_symbols(
                    2,
                    &[ChoiceColor::Blue, ChoiceColor::Black],
                )),
                &[Instruction::GainClassLevel(3)],
            )
        },
    ],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(MENACE)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayLinkedExileAnyColorAtClassLevel(
                3,
            )],
        },
    ],

    ..CardRules::EMPTY
};
