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

const BLITZ_MANA: Mana = [0, 0, 1, 0, 0, 0];
const BLITZ_CREATURE: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        x_symbols: 1,
        blitz: Some(&BlitzSpec {
            mana: ManaCost {
                colored: BLITZ_MANA,
                generic: 0,
            },
            life: 2,
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

const PAID_INSTANT: CardRules = CardRules {
    effect: Effect::Spell(TargetPlan::NONE, &[Instruction::ExileTopMayCastPaid]),
    ..CardRules::EMPTY
};
const FREE_INSTANT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::ExileTopCastFree {
            amount: AmountValue::Fixed(1),
            kinds: 1,
        }],
    ),
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_cost(game: &mut Game, wanted: CastCostClause) {
    let index = game
        .observe(game.actor().unwrap())
        .cast_costs
        .unwrap()
        .clauses
        .iter()
        .position(|row| !row.paid && row.clause == wanted)
        .expect("an unpaid printed Blitz cost");
    act(
        game,
        Action::ChooseCastCost {
            clause: index.try_into().unwrap(),
        },
    );
}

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

#[test]
fn only_the_exact_paid_search_result_can_blitz_and_rollback_restores_its_offer() {
    let artifact = Card::from_name("Candy Trail").unwrap();
    let _rules = fixture_rules::activate(&[
        (artifact, &SEARCH_ARTIFACT),
        (Card::GrizzlyBears, &BLITZ_CREATURE),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, artifact, Zone::Battlefield);
    let donor = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let found = spawn(&mut game, player, Card::GrizzlyBears, Zone::Library);
    let decoy = spawn(&mut game, player, Card::GrizzlyBears, Zone::Exile);
    let linker = put(&mut game, player, "Banishing Light", Zone::Battlefield);
    let returned = put(&mut game, player.other(), "Bear Cub", Zone::Exile);
    game.state.exile_links.push(ExileLink {
        source: game.object_ref(linker),
        exiled: game.object_ref(returned),
        return_zone: Zone::Battlefield,
        ability_origin: None,
    });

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
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: found });
    act(&mut game, Action::FinishSearch);
    let offered = game.object_ref(found);
    let blitz = Action::AnnounceBlitz { object: offered };
    let decoy = Action::AnnounceBlitz {
        object: game.object_ref(decoy),
    };

    game.state.players[player.index()].mana = [0; 6];
    reject(&mut game, blitz.clone());
    game.state.players[player.index()].mana = BLITZ_MANA;
    game.state.players[player.index()].life = 1;
    reject(&mut game, blitz.clone());
    game.state.players[player.index()].life = STARTING_LIFE;
    reject(&mut game, decoy);
    reject(
        &mut game,
        Action::CastExiledDuringResolution {
            object: offered,
            face: CastFace::Normal,
        },
    );

    let mut stale = game.clone();
    stale.move_object(found, Zone::Graveyard);
    stale.move_object(found, Zone::Exile);
    reject(&mut stale, blitz.clone());
    let object = stale.object_ref(found);
    reject(&mut stale, Action::AnnounceBlitz { object });

    let offer = game.snapshot();
    let mut aborted = game.clone();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == blitz)
        .unwrap();
    aborted.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, blitz.clone());
    assert_eq!(aborted.snapshot(), game.snapshot());
    assert!(aborted.state.cast_rollback.is_some());
    act(&mut aborted, Action::BeginOrderedCosts);
    choose_cost(&mut aborted, CastCostClause::Life(2));
    assert_eq!(
        aborted.state.players[player.index()].life,
        STARTING_LIFE - 2
    );
    aborted.finish_cast_rollback(false);
    assert_eq!(aborted.snapshot(), offer);
    assert!(aborted.legal_actions().contains(&blitz));

    act(&mut game, Action::BeginOrderedCosts);
    choose_cost(&mut game, CastCostClause::Life(2));
    choose_cost(&mut game, CastCostClause::Mana);
    act(
        &mut game,
        Action::PayCosts {
            payment: BLITZ_MANA,
        },
    );
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    let spell = game.state.stack.last().unwrap();
    assert_eq!(spell.x, Some(0));
    let cast = spell.cast.unwrap();
    assert_eq!((cast.origin, cast.method), (Zone::Exile, CastMethod::Blitz));
    assert_eq!(cast.payment, BLITZ_MANA);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE - 2);
    settle(&mut game);
    assert!(game.keywords(found).contains(Keywords::HASTE));
    game.state.step = Step::Main2;
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(found).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn a_paid_offer_allows_blitz_during_upkeep_and_a_free_offer_cannot_pay_it() {
    let paid = Card::from_name("Opt").unwrap();
    let free = Card::from_name("Shock").unwrap();
    let _rules = fixture_rules::activate(&[
        (paid, &PAID_INSTANT),
        (free, &FREE_INSTANT),
        (Card::GrizzlyBears, &BLITZ_CREATURE),
    ]);
    let player = Player::P1;
    for (definition, allows_blitz) in [(paid, true), (free, false)] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, definition, Zone::Hand);
        let found = spawn(&mut game, player, Card::GrizzlyBears, Zone::Library);
        game.begin_step(Step::Upkeep);
        game.state.players[player.index()].mana = [8; 6];
        cast(&mut game, source, None);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::Upkeep);
        let action = Action::AnnounceBlitz {
            object: game.object_ref(found),
        };
        assert_eq!(game.legal_actions().contains(&action), allows_blitz);
        act(&mut game, Action::FinishResolutionCasts);
        assert_eq!(game.object_view(found).zone, Zone::Exile);
        reject(&mut game, action);
    }
}
