//! Effective names in public destinations, owned-card checks and cast restrictions.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const LAND: Card = Card::from_catalogue_id(4991);
const SEARCH: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::search(SearchSpec {
            filter: SearchFilter::BasicLand,
            maximum: 1,
            reveal: true,
            tapped: true,
            destination: SearchDestination::HandOrBattlefieldIfControlledLandNamed(LAND),
        })],
    ),
    ..CardRules::EMPTY
};
const REVEAL: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::may(2),
            Instruction::RevealHandCheckOwnedName {
                name: "Grizzly Bears",
                skip: 1,
            },
            Instruction::WinGame,
        ],
    ),
    ..CardRules::EMPTY
};

fn resolve(g: &mut Game, spell: CardId) {
    cast(g, spell, None);
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn indexed(g: &Game, action: Action) -> Game {
    let actor = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let mut raw = g.clone();
    let mut child = g.clone();
    child.apply_index(actor, child.revision(), index).unwrap();
    act(&mut raw, action);
    assert_eq!(raw.snapshot(), child.snapshot());
    child
}

#[test]
fn search_reveals_only_the_found_basic_before_choosing_hand_or_tapped_entry() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    let p = Player::P0;
    let mut g = scenario(p);
    let stolen = put(&mut g, p.other(), "Wastes", Zone::Battlefield);
    g.state.objects[stolen as usize].controller = p;
    let card = put(&mut g, p, "Island", Zone::Library);
    let secret = put(&mut g, p, "Shock", Zone::Library);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    resolve(&mut g, spell);
    reject(&mut g, Action::ChooseSearch { card: secret });
    act(&mut g, Action::ChooseSearch { card });
    assert!(g.observe(p.other()).search_choice.is_none());
    assert!(g.observe(p.other()).zone_reveals.is_empty());
    act(&mut g, Action::FinishSearch);
    let view = g.observe(p.other());
    let choice = view.search_destination_choice.unwrap();
    assert_eq!(choice.cards.len(), 1);
    assert_eq!(choice.cards[0].id, card);
    assert_eq!(
        choice.destinations,
        [SearchDestination::Hand, SearchDestination::Battlefield]
    );
    assert_eq!(view.zone_reveals.len(), 1);
    assert_eq!(view.zone_reveals[0].card, Card::Island);
    assert!(!view.objects.iter().any(|o| o.id == secret));
    let check = g.snapshot();
    let choose = |destination| Action::ChooseSearchDestination { destination };
    reject(&mut g, choose(SearchDestination::Graveyard));
    let mut field = indexed(&g, choose(SearchDestination::Battlefield));
    let hand = indexed(&g, choose(SearchDestination::Hand));
    drop(g);
    assert_eq!(field.object_view(card).zone, Zone::Battlefield);
    assert!(field.object_view(card).tapped);
    assert_eq!(hand.object_view(card).zone, Zone::Hand);
    assert!(
        hand.observe(p.other())
            .known_hand
            .contains(&hand.object_ref(card))
    );
    assert_eq!(field.state.rng, hand.state.rng);
    field.restore(&check).unwrap();
    act(&mut field, choose(SearchDestination::Hand));
    assert_eq!(field.snapshot(), hand.snapshot());
}

#[test]
fn search_cannot_use_the_found_land_or_the_opponents_land_and_always_shuffles() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &SEARCH)]);
    let p = Player::P1;
    for (find, prohibited) in [(true, false), (false, false), (false, true)] {
        let mut g = scenario(p);
        put(&mut g, p.other(), "Wastes", Zone::Battlefield);
        put(&mut g, p, "Adarkar Wastes", Zone::Battlefield);
        if prohibited {
            let ashiok = put(&mut g, p.other(), "Ashiok, Dream Render", Zone::Battlefield);
            g.add_counter(ashiok, CounterKind::Loyalty, 5);
        }
        let card = put(&mut g, p, "Wastes", Zone::Library);
        let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
        let mut library = g.state.players[p.index()].library.to_vec();
        let mut rng = g.state.rng;
        if find {
            library.retain(|&id| id != card);
        }
        rng.shuffle(&mut library);
        resolve(&mut g, spell);
        if !prohibited {
            if find {
                act(&mut g, Action::ChooseSearch { card });
            }
            act(&mut g, Action::FinishSearch);
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if find { Zone::Hand } else { Zone::Library }
        );
        assert_eq!(g.state.rng, rng);
        assert_eq!(&g.state.players[p.index()].library[..], &library);
    }
}

#[test]
fn optional_reveal_checks_physical_cards_owned_in_all_four_zones() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &REVEAL)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let [hand, field, grave, exile] = [Zone::Hand, Zone::Battlefield, Zone::Graveyard, Zone::Exile]
        .map(|zone| spawn(&mut g, p, Card::GrizzlyBears, zone));
    g.state.objects[field as usize].controller = p.other();
    let other = put(&mut g, p, "Forest", Zone::Hand);
    let spell = spawn(&mut g, p, Card::Divination, Zone::Hand);
    resolve(&mut g, spell);
    let accept = Action::ChooseOptional { accept: true };
    let mut win = indexed(&g, accept.clone());
    assert_eq!(win.outcome(), Some(Outcome::Winner(p)));
    let known = win.observe(p.other()).known_hand;
    for card in [hand, other] {
        assert!(known.contains(&win.object_ref(card)));
    }
    win.restore(&g.snapshot()).unwrap();
    act(&mut win, Action::ChooseOptional { accept: false });
    assert_eq!(win.outcome(), None);
    assert!(win.observe(p.other()).known_hand.is_empty());

    for missing in [hand, field, grave, exile] {
        let mut miss = g.clone();
        miss.move_object(missing, Zone::Library);
        act(&mut miss, accept.clone());
        assert_eq!(miss.outcome(), None);
        assert!(
            miss.observe(p.other())
                .known_hand
                .contains(&miss.object_ref(other))
        );
    }
    let mut hidden = g.clone();
    hidden.remember_face_down_exile(hidden.object_ref(exile), 1 << p.index(), None);
    let mut foreign = g.clone();
    foreign.state.objects[field as usize].owner = p.other();
    foreign.state.objects[field as usize].controller = p;
    let mut token = g.clone();
    token.state.objects[field as usize].copy_kind = CopyKind::Token;
    let mut prevented = g.clone();
    put(
        &mut prevented,
        p.other(),
        "Herald of Eternal Dawn",
        Zone::Battlefield,
    );
    for mut miss in [hidden, foreign, token, prevented] {
        act(&mut miss, accept.clone());
        assert_eq!(miss.outcome(), None);
        assert!(
            miss.observe(p.other())
                .known_hand
                .contains(&miss.object_ref(hand))
        );
    }
}

const BOUNCE: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::OPPOSING_CREATURE)),
        &[Instruction::all_targets(
            TargetMove::HandProhibitNameUntilNextTurn,
        )],
    ),
    ..CardRules::EMPTY
};

#[test]
fn bounce_restricts_the_owner_as_caster_even_for_borrowed_cards_until_the_resolvers_next_turn() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BOUNCE)]);
    let p = Player::P1;
    let mut g = scenario(p);
    let stolen = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.state.objects[stolen as usize].controller = p.other();
    let borrowed = put(&mut g, p.other(), "Grizzly Bears", Zone::Exile);
    g.grant_exile_play_permission(p, g.object_ref(borrowed), false);
    let exile_cast = Action::AnnounceExile { card: borrowed };
    assert!(g.legal_actions().contains(&exile_cast));
    let spell = spawn(&mut g, p, Card::Shock, Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(stolen)));
    act(&mut g, Action::Pass);
    let before = g.snapshot();
    let mut live = indexed(&g, Action::Pass);
    assert_eq!(live.object_view(stolen).zone, Zone::Hand);
    for viewer in [p, p.other()] {
        assert_eq!(
            live.observe(viewer).owner_cast_prohibitions,
            [OwnerCastProhibitionView {
                player: p,
                name: "Grizzly Bears",
                until_next_turn_of: p,
            }]
        );
    }
    reject(&mut live, Action::AnnounceCast { card: stolen });
    reject(&mut live, exile_cast);
    assert!(!live.spell_origin_prohibited(p.other(), stolen, Card::GrizzlyBears));
    live.state.active = p.other();
    live.begin_turn();
    assert!(live.spell_origin_prohibited(p, stolen, Card::GrizzlyBears));
    live.state.active = p;
    live.begin_turn();
    assert!(!live.spell_origin_prohibited(p, stolen, Card::GrizzlyBears));
    assert!(live.observe(p).owner_cast_prohibitions.is_empty());

    live.restore(&before).unwrap();
    with_prevented_zone_move(live.object_ref(stolen), || act(&mut live, Action::Pass));
    assert_eq!(live.object_view(stolen).zone, Zone::Battlefield);
    assert!(live.spell_origin_prohibited(p, borrowed, Card::GrizzlyBears));

    g.move_object(stolen, Zone::Hand);
    g.move_object(stolen, Zone::Battlefield);
    g.state.objects[stolen as usize].controller = p.other();
    act(&mut g, Action::Pass);
    assert_eq!(g.object_view(stolen).zone, Zone::Battlefield);
    assert!(g.observe(p).owner_cast_prohibitions.is_empty());
}

#[test]
fn copied_battlefield_name_restricts_only_that_proposed_face() {
    let _rules = fixture_rules::activate(&[(Card::Shock, &BOUNCE)]);
    let owner = Player::P0;
    let caster = owner.other();
    let mut g = scenario(owner);
    let victim = put(&mut g, owner, "Grizzly Bears", Zone::Battlefield);
    let front = Card::from_name("Gwen Stacy").unwrap();
    let back = front.back_face().unwrap();
    g.apply_temporary_copy(
        g.object_ref(victim),
        CopyRecipe::new(back),
        CopyDeadline::EndOfTurn,
    );
    let face = spawn(&mut g, owner, front, Zone::Hand);
    let spell = spawn(&mut g, caster, Card::Shock, Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, Some(Target::Card(victim)));
    settle(&mut g);
    assert_eq!(g.object_view(victim).name(), "Grizzly Bears");
    assert_eq!(
        g.observe(owner).owner_cast_prohibitions[0].name,
        back.name()
    );
    reject(&mut g, Action::AnnounceBack { card: face });
    assert!(
        g.legal_actions()
            .contains(&Action::AnnounceCast { card: victim })
    );
    act(&mut g, Action::AnnounceCast { card: face });
    pay(&mut g);
    assert_eq!(g.state.stack.last().unwrap().source.unwrap().card, front);
}

#[test]
fn temporary_name_restrictions_are_indexed_once_per_legal_visit() {
    let actor = Player::P1;
    for (width, restrictions) in [(8, 64), (64, 8), (64, 64)] {
        let mut g = scenario(actor);
        g.prohibit_owner_casting_name(actor, actor, "");
        assert!(g.observe(actor).owner_cast_prohibitions.is_empty());
        for _ in 0..restrictions {
            g.prohibit_owner_casting_name(actor, actor, "Grizzly Bears");
        }
        let mut cards = Vec::new();
        for _ in 0..width {
            cards.push(put(&mut g, actor, "Grizzly Bears", Zone::Hand));
        }
        let last = *cards.last().unwrap();
        Game::take_relation_reads();
        let actions = g.legal_actions();
        let listed = Game::take_relation_reads();
        assert!(
            cards
                .iter()
                .all(|&card| !actions.contains(&Action::AnnounceCast { card }))
        );
        let rev = g.revision();
        assert_eq!(
            g.apply(actor, Action::AnnounceCast { card: last }),
            Err(Error::IllegalAction)
        );
        assert_eq!(rev, g.revision());
        let rejected = Game::take_relation_reads();
        for rows in [listed, rejected] {
            assert!(
                rows >= restrictions && rows <= 12 * (width + restrictions),
                "{width} cards and {restrictions} timed rules visited {rows} rows"
            );
        }
    }
}
