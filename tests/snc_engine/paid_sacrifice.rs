use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const NONLAND: SacrificeFilter = SacrificeFilter {
    kinds: 0,
    nonland: true,
    source_only: false,
    other: false,
    subtype: None,
    tokens: None,
    artifact_enchantment_or_token: false,
    keywords: Keywords::NONE,
};

const RESPONSE_SPELL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::OpponentsSacrificeMatchingPaidCardTypes,
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
    ),
    extras: &CardExtras {
        additional_cost: Some(AdditionalCost {
            kind: EffectChoiceKind::Sacrifice,
            filter: NONLAND,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const SEARCH_ARTIFACT: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
        sorcery: true,
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 1,
                    ..NONLAND
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CaptureSearchResult,
            Instruction::SearchCreatureWithMoreColorsThanSacrificed(SearchSpec {
                filter: SearchFilter::Creature,
                maximum: 1,
                destination: SearchDestination::Exile,
                tapped: false,
                reveal: false,
            }),
            Instruction::CastExiledSearchResultPaid,
        ],
    }],
    ..CardRules::EMPTY
};

#[test]
fn matching_sacrifice_uses_both_types_of_the_paid_artifact_creature() {
    let definition = Card::from_name("Divination").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &RESPONSE_SPELL)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let donor = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let artifact = put(&mut game, player.other(), "Candy Trail", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);

    act(&mut game, Action::AnnounceCast { card: spell });
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.actor(), Some(player.other()));
    let land_choice = Action::Sacrifice {
        object: game.object_ref(land),
    };
    reject(&mut game, land_choice);
    reject(&mut game, Action::DeclineEffectPayment);
    for recipient in [creature, artifact] {
        let mut child = game.clone();
        let object = child.object_ref(recipient);
        act(&mut child, Action::Sacrifice { object });
        settle(&mut child);
        assert_eq!(child.object_view(recipient).zone, Zone::Graveyard);
        assert_eq!(child.state.players[player.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn sacrifice_colors_qualify_the_search_then_only_the_exiled_result_can_be_cast() {
    let definition = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[(definition, &SEARCH_ARTIFACT)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let donor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let valid = put(
        &mut game,
        player,
        "Elas il-Kor, Sadistic Pilgrim",
        Zone::Library,
    );
    let too_few = put(&mut game, player, "Inspiring Overseer", Zone::Library);

    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::ChooseSearch { card: too_few });
    act(&mut game, Action::ChooseSearch { card: valid });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(valid).zone, Zone::Exile);

    let mut declined = game.clone();
    act(&mut declined, Action::FinishResolutionCasts);
    assert_eq!(declined.object_view(valid).zone, Zone::Exile);
    assert!(
        !declined
            .legal_actions()
            .contains(&Action::AnnounceExile { card: valid })
    );

    let object = game.object_ref(valid);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(game.object_view(valid).zone, Zone::Battlefield);
}
