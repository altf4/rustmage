use super::*;
#[test]
fn an_unanimated_changeling_counts_as_a_human_spirit_and_zombie() {
    let p = Player::P0;
    let mut g = scenario(p);
    let core = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert_eq!(g.object_view(core).kinds & 1, 0);
    for subtype in ["Human", "Spirit", "Zombie"] {
        assert!(g.has_subtype(core, subtype));
    }
    let squad = put(&mut g, p, "Resistance Squad", Zone::Hand);
    cast(&mut g, squad, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    let martyr = put(&mut g, p, "Katilda, Dawnhart Martyr", Zone::Battlefield);
    assert_eq!(stats(&g, martyr), (2, 2));
    g.move_object(martyr, Zone::Hand);
    put(&mut g, p, "Geralf, Visionary Stitcher", Zone::Battlefield);
    assert!(g.object_view(core).keywords.contains(Keywords::FLYING));
    let chill = put(&mut g, p, "Chill of the Grave", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut g, chill, Some(Target::Card(squad)));
    settle(&mut g);
    assert!(g.object_view(squad).tapped);
    let mut g = scenario(p);
    let conj = put(&mut g, p, "Necroduality", Zone::Battlefield);
    let core = put(&mut g, p, "Firdoch Core", Zone::Hand);
    cast(&mut g, core, None);
    settle(&mut g);
    let copies: Vec<_> = (0..g.state.objects.len() as CardId)
        .filter(|&id| g.object_view(id).is_token())
        .collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(g.object_view(copies[0]).name, "Firdoch Core");
    assert_eq!(g.object_view(copies[0]).kinds & 1, 0);
    g.state.active = p.other();
    g.state.priority = p.other();
    let threat = put(&mut g, p.other(), "Hill Giant", Zone::Hand);
    cast(&mut g, threat, None);
    act(&mut g, Action::Pass);
    let snare = put(&mut g, p, "Geistlight Snare", Zone::Hand);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut g, snare, Some(Target::Spell(threat)));
    act(&mut g, Action::Pass);
    act(&mut g, Action::Pass);
    act(&mut g, Action::DeclineResolutionMana);
    settle(&mut g);
    assert_eq!(g.object_view(threat).zone, Zone::Graveyard);
    assert_eq!(g.object_view(conj).zone, Zone::Battlefield);
}

#[test]
fn supernatural_rescue_gains_flash_from_a_kindred_spirit_and_rejection_still_requires_a_creature() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let rescue = put(&mut g, p, "Supernatural Rescue", Zone::Hand);
    let bearer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::Pass);
    reject(&mut g, Action::AnnounceCast { card: rescue });
    let core = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    assert_eq!(g.object_view(core).kinds & 1, 0);
    cast(&mut g, rescue, Some(Target::Card(bearer)));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    settle(&mut g);
    assert_eq!(
        g.object_view(rescue).attached_to,
        Some(g.object_ref(bearer))
    );
    let mut g = scenario(p);
    put(&mut g, p.other(), "Firdoch Core", Zone::Battlefield);
    let spell = put(&mut g, p, "Lunar Rejection", Zone::Hand);
    reject(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::AnnounceCleave {
            card: spell,
            face: CastFace::Normal,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
}

#[test]
fn a_noncreature_kindred_vampire_spell_can_share_the_name_in_a_circle() {
    let p = Player::P0;
    let mut g = scenario(p);
    let core = put(&mut g, p.other(), "Firdoch Core", Zone::Battlefield);
    g.state.priority = p.other();
    act(&mut g, activate(core, 1));
    pay(&mut g);
    settle(&mut g);
    g.state.priority = p;
    let circle = put(&mut g, p, "Circle of Confinement", Zone::Hand);
    cast(&mut g, circle, None);
    choose_trigger_target(&mut g, Target::Card(core));
    settle(&mut g);
    assert_eq!(g.object_view(core).zone, Zone::Exile);
    g.state.active = p.other();
    g.state.priority = p.other();
    let next = put(&mut g, p.other(), "Firdoch Core", Zone::Hand);
    cast(&mut g, next, None);
    settle(&mut g);
    assert_eq!(g.object_view(next).kinds & 1, 0);
    assert_eq!(g.state.players[p.index()].life, 22);
}
