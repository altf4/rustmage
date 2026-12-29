const DION_FLYING: KeywordGrant = KeywordGrant::source(Keywords::FLYING).during_your_turn();
const KNIGHT_FLYING: KeywordGrant = KeywordGrant {
    recipients: KeywordRecipients::Matching(CreatureFilter {
        other: true,
        subtype: Some("Knight"),
        ..CreatureFilter::YOURS
    }),
    ..DION_FLYING
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(DION_FLYING),
            StaticAbilityFragment::KeywordGrant(KNIGHT_FLYING),
        ],
    }],
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5236),
        1,
    )])],
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                ..ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::White; 2]))
            },
            &[Instruction::ExileBattlefieldSourceReturn {
                transformed: true,
                under_owner: true,
            }],
        )
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
