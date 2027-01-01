use crate::support::*;
use rustmage::PaidCastOrigin;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn attackers(g: &mut Game) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
}

fn blocks(g: &mut Game, attacker: CardId, blocker: CardId) {
    attackers(g);
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.state.pending, Pending::Blockers);
    reject(g, Action::Block { attacker, blocker });
}

fn must_attack(g: &mut Game, card: CardId) {
    attackers(g);
    let mut tapped = g.clone();
    tapped.state.objects[card as usize].tapped = true;
    act(&mut tapped, Action::FinishAttackers);
    reject(g, Action::FinishAttackers);
    act(g, Action::Attack { card });
    act(g, Action::FinishAttackers);
}

fn bestow(
    name: &str,
    cost: ManaCost,
    mana: Mana,
    value: u64,
    body: (i128, i128),
) -> (Game, CardId, CardId) {
    let mut g = scenario(P);
    let card = put(&mut g, P, name, Zone::Hand);
    let action = Action::AnnouncePrintedManaAlternative {
        object: g.object_ref(card),
        face: CastFace::Bestow,
        cost,
        flash_surcharge: false,
        origin: PaidCastOrigin::Ordinary,
    };
    reject(&mut g, action.clone());
    let host = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let mut cheap = g.clone();
    cheap.state.players[P.index()].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut cheap, action.clone());
    g.state.players[P.index()].mana = mana;
    let before = g.snapshot();
    let mut indexed = g.clone();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    indexed.apply_index(P, g.revision(), index).unwrap();
    act(&mut g, action);
    assert_eq!(indexed.snapshot(), g.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    pay(&mut g);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.state.stack.last().unwrap().mana_value(), value);
    let spell = g.object_view(card);
    assert_eq!(spell.kinds, ENCHANTMENT_KIND);
    assert!(spell.has_subtype("Aura"));
    let mut stale = g.clone();
    stale.move_object(host, Zone::Hand);
    settle(&mut stale);
    assert!(stale.is_creature(card));
    assert_eq!(stale.object_view(card).controller, P);
    assert_eq!(stats(&stale, card), body);

    settle(&mut g);
    assert!(!g.is_creature(card));
    assert_eq!(g.object_view(card).controller, P);
    assert_eq!(g.object_view(card).attached_to, Some(g.object_ref(host)));
    assert_eq!(stats(&g, host), (2 + body.0, 2 + body.1));
    (g, card, host)
}

fn detach(g: &mut Game, card: CardId, host: CardId) {
    let aura = g.object_ref(card);
    g.move_object(host, Zone::Graveyard);
    g.state_based_actions();
    assert_eq!(g.object_ref(card), aura);
    assert_eq!(g.object_view(card).controller, P);
    assert!(g.is_creature(card));
    assert!(!g.has_subtype(card, "Aura"));
}

#[test]
fn scarhide_prevents_blocks_by_the_opposing_bearer_and_by_its_own_creature_form() {
    let (mut g, card, host) = bestow(
        "Gnarled Scarhide",
        ManaCost::with_symbols(3, &[ChoiceColor::Black]),
        [0, 0, 1, 0, 0, 3],
        1,
        (2, 1),
    );
    let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    blocks(&mut g.clone(), attacker, host);
    let mut free = g.clone();
    free.move_object(card, Zone::Exile);
    assert!(free.can_block_pair(host, attacker));
    detach(&mut g, card, host);
    assert_eq!(stats(&g, card), (2, 1));
    g.finish_cleanup();
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    blocks(&mut g, enemy, card);

    let mut regular = scenario(P);
    let ordinary = put(&mut regular, P, "Gnarled Scarhide", Zone::Hand);
    regular.state.players[P.index()].mana = [0, 0, 1, 0, 0, 0];
    cast(&mut regular, ordinary, None);
    settle(&mut regular);
    assert!(regular.has_subtype(ordinary, "Minotaur"));
    assert!(regular.keywords(ordinary).contains(Keywords::CANT_BLOCK));
}

#[test]
fn warhound_demands_attacks_by_the_bearer_then_by_the_detached_or_normally_cast_dog() {
    let (mut g, card, host) = bestow(
        "Mogis's Warhound",
        ManaCost::with_symbols(2, &[ChoiceColor::Red]),
        [0, 0, 0, 1, 0, 2],
        2,
        (2, 2),
    );
    g.finish_cleanup();
    must_attack(&mut g.clone(), host);
    let mut free = g.clone();
    free.move_object(card, Zone::Exile);
    attackers(&mut free);
    act(&mut free, Action::FinishAttackers);
    g.finish_cleanup();
    detach(&mut g, card, host);
    assert_eq!(stats(&g, card), (2, 2));
    must_attack(&mut g, card);

    let mut regular = scenario(P);
    let ordinary = put(&mut regular, P, "Mogis's Warhound", Zone::Hand);
    regular.state.players[P.index()].mana = [0, 0, 0, 1, 0, 1];
    cast(&mut regular, ordinary, None);
    settle(&mut regular);
    let mut sick = regular.clone();
    attackers(&mut sick);
    act(&mut sick, Action::FinishAttackers);
    regular.finish_cleanup();
    regular.finish_cleanup();
    must_attack(&mut regular, ordinary);
}
